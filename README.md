# Clean Money Moves

Six clients. One of them is laundering money. Catch them before the money disappears.

Clean Money Moves is a browser game of AML investigation. Day by day you review real-looking transactions with only the view a real bank has, then decide who to report. You get two Suspicious Activity Reports. Each case builds your eye for genuine red flags and for the patterns that only look suspicious. Cases come from realistic synthetic bank data with known ground truth. After every game, a debrief shows the whole scheme, including the hops your bank never saw.

**Status:** Phase 1 (single player) in progress, step 4 of 5: implementation, starting with scenario 28 end to end. The design is agreed (`docs/DESIGN.md`); the implementation plan is in `docs/DECISIONS.md`. Milestone M0 (the contract: scenario format, fixture, API types) is done; M1 (core flow end to end on the fixture) is done: the game core (`crates/game`) is done, and the server (`crates/server`) has players, the case list, storage, starting and resuming games, and every action (End day, File SAR, give up) with safe retries and stale-version checks, through all four outcomes, plus the dev reset, the deterministic debrief, and a leak test over HTTP that checks every response a player can reach through every outcome; M1's server track is done. The web app (`web/`, React + Vite) has its API client (player token, version checks, safe retries) and plays a day: the case list, the briefing, a tab per client with its card and its transactions (latest day first), End day, File SAR (with an optional reason) on a client's card, the next morning's banner and the cleared client, the verdict screen (with what the SAR that ended the game found, and your SARs) and the deterministic debrief (the launderer and cash-out, the pattern, the launderer's story, a day-by-day money timeline, your SARs with a decoy's misconception explained under a wrong SAR on it, and the launderer's transactions through the cash-out with the laundering ones marked), with a refresh resuming the game where it was, and an ended case opening its debrief from the case list; M1's web track is done. Scenario lint now checks content (six clients, decoys, no blank text, no dataset IDs, no two transactions identical apart from their ID), and the extractor (`crates/extract`) reads HI-Small, selects a scenario's data and draws its disguise (opaque IDs, the time-of-day warp, bank names and account numbers), its `stub` command lists what still needs authored text, and its `build` command joins the authored content to the data and writes a linted scenario file, never over an existing version, and the `scenario-baselines` command checks that no simple strategy (highest volume, most cash, most counterparties, most foreign currency, most one-off counterparties) picks the launderer on any SAR day; scenario 28's file is built from authored content in the private admin repository and passes lint and every baseline there; M1's track A is done. The server will be hosted on Fly.io, with CI keeping the game core buildable for phones (wasm32); the production container (a Docker image serving the web app and the API from one origin, with a health check and `fly.toml`) and the deploy from CI (`main` to Fly.io, with the scenario files from the admin repository and daily volume snapshots as backups) are done; M1's deploy track is done. M2 (features) is in progress: the app has its dark theme and the deterministic debrief (its flow graph drawing and the LLM feedback are next). Scenario drafts are in the private admin repository; tech spike findings in `spike/FINDINGS.md`.

## Setup

**1. Dataset.** Download the HI-Small files from Kaggle's [IBM Transactions for Anti Money Laundering (AML)](https://www.kaggle.com/datasets/ealtman2019/ibm-transactions-for-anti-money-laundering-aml) into `data/raw/`:

- `HI-Small_Trans.csv`
- `HI-Small_Patterns.txt`
- `HI-Small_accounts.csv`

With the [Kaggle CLI](https://github.com/Kaggle/kaggle-api) and a configured API token:

```bash
for f in HI-Small_Trans.csv HI-Small_Patterns.txt HI-Small_accounts.csv; do kaggle datasets download ealtman2019/ibm-transactions-for-anti-money-laundering-aml -f "$f" -p data/raw --unzip; done
```

`data/` is gitignored. Never commit it.

**2. Spike environment** (Python, analysis only). This needs [uv](https://docs.astral.sh/uv/):

```bash
cd spike && uv sync
```

```bash
uv run jupyter lab
```

**3. The game.** Not playable yet. The Rust workspace builds and tests with:

```bash
cargo test --workspace
```

The API server runs on the fixture with:

```bash
mkdir -p /tmp/ftml/scenarios/fixture && cp fixtures/scenarios/fixture/v1.json /tmp/ftml/scenarios/fixture/
SCENARIOS_DIR=/tmp/ftml/scenarios DATABASE_PATH=/tmp/ftml/db.sqlite cargo run -p server
```

`PORT` (default 8080) and `DEV_MODE=1` (dev-only routes) are optional.

The production container serves the built web app and the API from one origin. To run it on the fixture, with the database kept in `/tmp/ftml/data` across restarts:

```bash
docker build -t ftml .
docker run -p 8080:8080 -v "$PWD/fixtures/scenarios:/app/scenarios:ro" -v /tmp/ftml/data:/data ftml
```

Then open http://localhost:8080. `GET /api/v1/health` is the host's health check. Outside Docker, `WEB_DIR=web/dist` (after `npm run build` in `web/`) makes the server serve the app the same way.

**4. Deploy.** CI deploys `main` to Fly.io after CI passes (`.github/workflows/deploy.yml`), with the scenario files (`scenarios/*/v*.json`) from the private admin repository. One-time setup by the owner:

- On Fly: `fly apps create <app>`, then `fly volumes create game_data --region <region> --size 1 --app <app>` (the region matches `primary_region` in `fly.toml`), and a deploy token: `fly tokens create deploy --app <app>`.
- On the admin repository: a read-only deploy key (Settings → Deploy keys, "Allow write access" off), holding the public half of a new SSH key pair.
- On this repository, a `production` environment (Settings → Environments) limited to the `main` branch, with secrets `FLY_API_TOKEN` (the deploy token), `ADMIN_REPO_DEPLOY_KEY` (the private half of the deploy key) and `ANTHROPIC_API_KEY`, and a variable `FLY_APP` (the app name).

Backups are Fly volume snapshots: daily, kept 14 days, and one before each deploy (`fly volumes snapshots list <volume id>`). To restore one: `fly volumes create game_data --snapshot-id <id> --region <region> --size 1 --app <app>`, destroy the machine (`fly machine destroy --force <machine id>`) and the old volume (`fly volumes destroy <old volume id>`), then run the Deploy workflow by hand, which starts a new machine on the restored volume.

## Layout

```
docs/PRD.md        full product design (source of truth)
docs/DECISIONS.md  defaults and rulings that refine the PRD
docs/ALTERNATIVES.md  options weighed against those rulings and not chosen
docs/DESIGN.md     single-player design (agreed)
crates/scenario    scenario file format: types, loading, validation
crates/game        game state machine, visibility and the player view
crates/server      axum JSON API, SQLite storage, players
crates/extract     CLI: HI-Small + private config → scenario data (reading, selection, disguise and the authoring stub so far)
fixtures/          hand-written fixture scenario for tests and CI
web/               browser app: React + Vite, API client, generated API types
spike/             throwaway Python analysis and notebooks (not part of the product)
data/raw/          HI-Small dataset (gitignored)
```

See [docs/PRD.md](docs/PRD.md) for the full design.

## Credits

Transaction data comes from IBM's AMLworld synthetic dataset, described in E. Altman et al., ["Realistic Synthetic Financial Transactions for Anti-Money Laundering Models"](https://arxiv.org/abs/2306.16424), NeurIPS 2023 Datasets & Benchmarks. See also [IBM/AML-Data](https://github.com/IBM/AML-Data). The data is published on [Kaggle](https://www.kaggle.com/datasets/ealtman2019/ibm-transactions-for-anti-money-laundering-aml) under the [Community Data License Agreement – Sharing 1.0](https://cdla.dev/sharing-1-0/); data served by the game is shared under the same licence.
