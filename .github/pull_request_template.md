## What and why

<!-- One or two sentences. Link the PRD / DESIGN.md / DECISIONS.md sections this implements. -->

## Verification

### Red

<!-- Tests written first and seen failing for the intended reason: test names and a trimmed failure output. -->

### Green

<!-- The commands run and their result (tests, clippy, coverage, mutants). -->

### Refactor

<!-- What was cleaned up after green (duplication, long functions, names, test helpers), with the commit. Tests stay green and keep their expected values; call out any deliberate API change. If nothing needed it, say why. -->

### Mutants

<!-- `cargo-mutants --in-diff` result. List each `#[mutants::skip]` added and why the mutant is equivalent. -->

### Visual evidence

<!-- Frontend changes only: phone and desktop screenshots from the Playwright run, embedded from the `pr-evidence` branch; link the CI artifact for videos. -->

### Not verified

<!-- Anything not checked, and why. "Nothing" is a valid answer only if true. -->
