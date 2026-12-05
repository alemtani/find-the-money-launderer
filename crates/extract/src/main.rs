//! `extract select DATA_DIR CONFIG`: read HI-Small and print what the config selects.
//! `extract stub DATA_DIR CONFIG [CONTENT]`: print every counterparty and transaction that
//! `CONTENT` (the scenario's `content.toml`, if any yet) gives no text, for authoring.
//! `extract build DATA_DIR CONFIG CONTENT OUT_DIR`: join the content to the selected, disguised
//! data, lint it, and write `OUT_DIR/<id>/v<n>.json` (never over an existing one); print its path.
//!
//! They read dataset keys, and the first two print them, so run them only where the answer key
//! may be seen: locally, on the admin repository's data. Exit codes:
//! 0 done, 1 the config, content or data can't give a scenario, 2 bad usage.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use extract::{
    DataFiles, ExtractError, Selection, Written, disguise, join, read_config, read_content,
    read_written, select, stub, write_scenario,
};

const USAGE: &str = "usage: extract select DATA_DIR CONFIG
       extract stub DATA_DIR CONFIG [CONTENT]
       extract build DATA_DIR CONFIG CONTENT OUT_DIR";

fn main() -> ExitCode {
    let args: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let Some(result) = run(&args) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    match result {
        Ok(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(1)
        }
    }
}

/// The command's output, or `None` for bad usage.
fn run(args: &[PathBuf]) -> Option<Result<String, ExtractError>> {
    let (command, rest) = args.split_first()?;
    Some(match (command.to_str()?, rest) {
        ("select", [data, config]) => {
            selected(data, config).map(|(pattern, s)| summary(&s, pattern))
        }
        ("stub", [data, config, content @ ..]) if content.len() <= 1 => {
            stub_text(data, config, content.first())
        }
        ("build", [data, config, content, out]) => {
            build(data, config, content, out).map(|path| format!("{}\n", path.display()))
        }
        _ => return None,
    })
}

fn selected(data: &Path, config: &Path) -> Result<(u32, Selection), ExtractError> {
    let config = read_config(config)?;
    let selection = select(&DataFiles::in_dir(data), &config)?;
    Ok((config.pattern, selection))
}

fn stub_text(
    data: &Path,
    config: &Path,
    content: Option<&PathBuf>,
) -> Result<String, ExtractError> {
    let written = match content {
        Some(path) => read_written(path)?,
        None => Written::default(),
    };
    let (_, selection) = selected(data, config)?;
    Ok(stub(&selection, &written))
}

fn build(data: &Path, config: &Path, content: &Path, out: &Path) -> Result<PathBuf, ExtractError> {
    let config = read_config(config)?;
    let content = read_content(content)?;
    let selection = select(&DataFiles::in_dir(data), &config)?;
    let disguise = disguise(&selection, config.seed, &content.bank_names)?;
    let scenario = join(&selection, &disguise, &content)?;
    write_scenario(out, &scenario)
}

fn summary(s: &Selection, pattern: u32) -> String {
    let typology = format!("{:?}", s.typology);
    let laundering = s.transactions.iter().filter(|t| t.laundering).count();
    let rates: Vec<String> = s
        .usd_rates
        .iter()
        .map(|(c, r)| format!("{c:?} {r}"))
        .collect();
    format!(
        "pattern {pattern}: {}\nlaunderer: {}\ncash-out: day {}, row {}\n\
         transactions: {}, of which {laundering} laundering\nhidden hops: {}\nUSD per unit: {}\n",
        kebab(&typology),
        s.launderer,
        s.cash_out_day,
        s.cash_out_row,
        s.transactions.len(),
        s.hidden_hops.len(),
        rates.join(", "),
    )
}

/// `GatherScatter` → `gather-scatter`.
fn kebab(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            out.push('-');
        }
        out.extend(c.to_lowercase());
    }
    out
}
