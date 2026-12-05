# Find the Money Launderer

A browser game for practicing anti-money-laundering (AML) detection. In single player, you're a banker with 6 clients, and one of them is laundering money. You read real-looking transaction data from the IBM AMLworld HI-Small dataset and file a SAR before the launderer cashes out.
**`docs/PRD.md` is the source of truth for requirements.** Defaults and review rulings that refine it are in `docs/DECISIONS.md`. Add new ones there.

## Dev plan (PRD §10, Phase 1 only)

1. Tech spike (§4.1): data findings and visualizations → `spike/FINDINGS.md`. **Checkpoint: review.** Done.
2. Scenario drafting (§4.2–4.3): 3 scenarios, reviewed, frozen, passing lint and heuristic baselines. Essentially done.
   Start from `spike/FINDINGS.md` and `docs/DECISIONS.md`. Picks (ruled): fan-in 183, fan-out 211, gather-scatter 28. Drafts: `drafts/` in the private admin repository (`alemtani/find-the-money-launderer-admin`), data export: `spike/scenario_drafts.py`. **Scenario 28 goes first**: review, freeze, then design and build it end to end. 183 and 211 are reviewed later. 28's profiles are agreed; its debrief text is reviewed before freeze (DECISIONS.md).
3. Design: architecture, data flow, and an end-to-end walkthrough with edge cases. **Checkpoint: design review.** Done: `docs/DESIGN.md` (designed around scenario 28); open items in its §7.
4. Implementation: one scenario end to end, then the other two. ← **CURRENT STEP**. Plan in DECISIONS.md, "Implementation plan (step 4)": M0 contract (scenario types, fixture, `ts-rs` view types, private admin repo) → M1 core flow end to end on the fixture (tracks: data, Rust core, web, deploy) → M2 features in parallel → M3 content, freeze 28, then 183 and 211.
   **Track B progress** (seven phases, strictly in order; scope of each, and its split into PRs, in DECISIONS.md, "Implementation plan (step 4)"): B1 state machine · B2 visibility and facts · B3 view · B4 server skeleton · B5 games (B5a, B5b) · B6 actions (B6a, B6b) · B7 dev reset, debrief stub, leak test (B7a, B7b). **Track B is done: M1 track B complete.** Each PR runs in a fresh session: read this marker, branch from `main`, do that PR's scope, open the PR, and move the marker in that PR.
   **Track A progress** (six phases, in order, alongside track B; scope and split in the same section): A1 content rules in lint · A2 extract reading · A3 disguise (A3a, A3b) · A4 content and output (A4a, A4b, A4c) · A5 baselines · A6 scenario 28 in the admin repository. **Track A is done: M1 track A complete.** Same routine as track B.
   **Track D progress** (three PRs, in order, alongside tracks A to C; scope in the same section): D1 host ruling and core-portability guard · D2 production container · D3 deploy from CI. **Track D is done: M1 track D complete.**
   **Track C progress** (four phases, in order, after track B's endpoints; scope in the same section): C1 scaffold and API client · C2 playing a day · C2b client tabs · C3 SARs and the end. **Track C is done: M1 track C complete.**
5. Testing: unit tests, scenario lint, heuristic baselines, AI agent eval, and phone playtests.

Phase 2 (multiplayer) is context only. Don't build it.

## Hard rules

- Rust for everything authoritative: game logic, hidden information, scenario extraction and the axum JSON API. TypeScript (React) only for the browser app in `web/`, which displays and never decides. Python only in `spike/`, for throwaway analysis.
- Never commit `data/` (it's gitignored). Never commit secrets (`.env`, `kaggle.json`).
- Never commit real scenario files, their extractor config or the disguise seed to this public repository. They belong in the private admin repository (DESIGN.md §6.9). Tests use the hand-written fixture.
- Hidden information never reaches the browser before the debrief: the launderer, the `Is Laundering` labels, the cash-out day, and future days' transactions.
- The only LLM call in the product is the end-of-game debrief. No LLM use during gameplay.
- Architecture is proposed and agreed in the design review, not decided unilaterally.

## Working style

- Stop for review at each checkpoint above. Don't run ahead into the next step.
- Keep the "current step" marker above and the README status line up to date.
- Before writing a phase's tests, post its public signatures and the call site of the phase that uses them, for a quick review.
- Small PRs: at most about 400 changed lines of non-test code and about 800 of diff in all (generated files and test data excluded). Prefer an established crate to hand-rolled code, and build nothing for a later PR ahead of time. Over budget: split, or say why in the PR (DECISIONS.md, Verification).
- Review depth follows risk: track B and track C's API client (C1) are reviewed closely; track A merges on green CI after a skim of its new rulings, except A3 (disguise). Open every PR with a short review guide: what's worth reading, with file and line, and what can be skipped.
- Pushed docs hold finalized context only: what was decided and why. No history of how we got there. The exception is a legitimate alternative that was viable but not chosen, recorded with its concrete pros and cons.

## Definition of done

Rules in `docs/DECISIONS.md`, "Verification". In short:

- Red-green-refactor for `crates/*`: write the test, see it fail for the intended reason, make it pass, then refactor as its own step (own commit, tests unchanged and green) and record it in the PR's "Refactor" section. Expected values come from the fixture by hand, never from the code under test. Functions stay under 80 lines (`clippy.toml`).
- Unit, integration (real HTTP, temp SQLite, fixture), the leak test and Playwright E2E as each applies. All CI checks green, including `cargo-mutants --in-diff` (no missed mutants) and coverage floors (`crates/game` ≥ 90%).
- Frontend changes: phone and desktop screenshots from the Playwright run, pushed to the orphan `pr-evidence` branch (folder named after the working branch) and embedded in the PR.
- Finish with a PR filled in from `.github/pull_request_template.md`: red run, green run, mutants, evidence, what wasn't verified. Never merge.

## Run / test / lint

- Spike: `cd spike && uv sync`, then `uv run jupyter lab` (or `uv run jupyter nbconvert --execute --to notebook --inplace <nb>.ipynb`).
- Data: HI-Small CSVs in `data/raw/` (see README).
- Rust (toolchain pinned in `rust-toolchain.toml`): `cargo test --workspace` (also regenerates the `ts-rs` types in `web/src/api/generated/`; commit them), `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`.
- Mutants: `git diff origin/main -- '*.rs' > target/pr.diff && cargo mutants --workspace --in-diff target/pr.diff`. Coverage: `cargo llvm-cov --workspace --json --summary-only --output-path target/cov.json && scripts/check-coverage.sh target/cov.json` (floors in `coverage-floors.json`).
- Server on the fixture: `SCENARIOS_DIR=<dir holding fixture/v1.json> DATABASE_PATH=<file> cargo run -p server` (`PORT`, default 8080; `DEV_MODE=1`). Integration tests use the harness in `crates/server/tests/common/`.
- Container (DECISIONS.md, track D): `docker build -t ftml .`, then `docker run -p 8080:8080 -v "$PWD/fixtures/scenarios:/app/scenarios:ro" -v <dir>:/data ftml` serves the app at `/` and the API on the fixture. `WEB_DIR=<web/dist>` makes `cargo run -p server` serve a built app too. Deploy: `.github/workflows/deploy.yml` deploys `main` to Fly.io after CI; owner setup in the README.
- Web: `cd web && npm ci && npm run typecheck && npm test` (Vitest). Dev: run the server, then `API_PORT=<its port> npm run dev` (Vite proxies `/api`). E2E: `npm run e2e` (Playwright starts the server on the fixture and Vite itself; in CI, `npx playwright install --with-deps chromium` first).
- Fixture: `fixtures/scenarios/fixture/v1.json`, with hand-worked expected values in `EXPECTED.md` next to it.
