#!/usr/bin/env bash
# Check per-crate line coverage against coverage-floors.json.
# Usage: scripts/check-coverage.sh <llvm-cov summary JSON>
# The JSON comes from `cargo llvm-cov --workspace --json --summary-only`.
set -euo pipefail

report="$1"
floors="$(dirname "$0")/../coverage-floors.json"
root="$(cd "$(dirname "$0")/.." && pwd)"
failed=0

for crate in $(jq -r 'keys[] | select(startswith("_") | not)' "$floors"); do
  floor="$(jq -r --arg c "$crate" '.[$c]' "$floors")"
  read -r covered total < <(jq -r --arg prefix "$root/crates/$crate/src/" '
    [.data[0].files[] | select(.filename | startswith($prefix)) | .summary.lines]
    | "\(map(.covered) | add // 0) \(map(.count) | add // 0)"' "$report")
  if [ "$total" -eq 0 ]; then
    echo "$crate: no lines yet (floor ${floor}%)"
    continue
  fi
  pct="$(awk -v c="$covered" -v t="$total" 'BEGIN { printf "%.2f", 100 * c / t }')"
  if awk -v p="$pct" -v f="$floor" 'BEGIN { exit !(p < f) }'; then
    echo "FAIL $crate: ${pct}% of $total lines, floor ${floor}%"
    failed=1
  else
    echo "ok   $crate: ${pct}% of $total lines, floor ${floor}%"
  fi
done

exit "$failed"
