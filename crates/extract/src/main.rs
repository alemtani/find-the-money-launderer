//! `extract select DATA_DIR CONFIG`: read HI-Small and print what the config selects.
//!
//! The summary names the launderer and the cash-out, so run it only where the answer key may
//! be seen: locally, on the admin repository's data. Exit codes: 0 selected, 1 the config or
//! the data can't give a scenario, 2 bad usage.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use extract::{Config, DataFiles, ExtractError, Selection, read_config, select};

const USAGE: &str = "usage: extract select DATA_DIR CONFIG";

fn main() -> ExitCode {
    let args: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let [command, data, config] = &args[..] else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    if command != Path::new("select") {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    match run(data, config) {
        Ok((config, s)) => {
            print!("{}", summary(&s, config.pattern));
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(1)
        }
    }
}

fn run(data: &Path, config: &Path) -> Result<(Config, Selection), ExtractError> {
    let config = read_config(config)?;
    let selection = select(&DataFiles::in_dir(data), &config)?;
    Ok((config, selection))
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
