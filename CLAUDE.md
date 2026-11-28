# Find the Money Launderer

A browser game for practicing anti-money-laundering (AML) detection. In single player, you're a banker with 6 clients, and one of them is laundering money. You read real-looking transaction data from the IBM AMLworld HI-Small dataset and file a SAR before the launderer cashes out.
**`docs/PRD.md` is the source of truth for requirements.** Defaults and Alex's rulings that refine it are in `docs/DECISIONS.md`. Add new ones there.

## Dev plan (PRD §10, Phase 1 only)

1. Tech spike (§4.1): data findings and visualizations → `spike/FINDINGS.md`. **Checkpoint: review with Alex.** ← **CURRENT STEP**
2. Scenario drafting (§4.2–4.3): 3 scenarios, reviewed by Alex, frozen, passing lint and heuristic baselines.
3. Design: architecture, data flow, and an end-to-end walkthrough with edge cases. **Checkpoint: review with Alex.**
4. Implementation: one scenario end to end, then the other two.
5. Testing: unit tests, scenario lint, heuristic baselines, AI agent eval, and phone playtests.

Phase 2 (multiplayer) is context only. Don't build it.

## Hard rules

- Rust for anything that serves the game, including scenario extraction (axum + htmx). Python only in `spike/`, for throwaway analysis.
- Never commit `data/` (it's gitignored). Never commit secrets (`.env`, `kaggle.json`).
- Hidden information never reaches the browser before the debrief: the launderer, the `Is Laundering` labels, the cash-out day, and future days' transactions.
- The only LLM call in the product is the end-of-game debrief. No LLM use during gameplay.
- Don't design the architecture on your own. Propose it to Alex.

## Working style

- Alex is learning Rust through practice. When writing Rust, briefly explain any idiom or ownership/borrowing choice that isn't obvious. Keep it to a sentence or two and don't lecture.
- Stop for Alex's review at each checkpoint above. Don't run ahead into the next step.
- Keep the "current step" marker above and the README status line up to date.

## Run / test / lint

- Spike: `cd spike && uv sync`, then `uv run jupyter lab` (or `uv run jupyter nbconvert --execute --to notebook --inplace <nb>.ipynb`).
- Data: HI-Small CSVs in `data/raw/` (see README).
- Rust: none yet. The workspace has no crates. Fill this in during step 4.
