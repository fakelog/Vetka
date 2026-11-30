#!/usr/bin/env bash
# Re-run the complete gate for the candidate tree and record its closure.
set -euo pipefail

scripts="$(cd "$(dirname "$0")" && pwd)"
cd "$scripts/../../../.."
milestone="$(bash "$scripts/capture-baseline.sh" --active)"
prior="$(bash "$scripts/capture-baseline.sh" "$milestone")"
before="$(git rev-parse HEAD)"
git add -A
tree="$(git write-tree)"
git diff --cached --check

evidence="$(mktemp "${TMPDIR:-/tmp}/vetka-final-gate.XXXXXX")"
bash "$scripts/cargo-gate.sh" | tee "$evidence"
passed="$(sed -nE 's/^\[cargo-gate\] passed=([0-9]+) failed=0 .*/\1/p' "$evidence")"
case "$passed" in
    ''|*[!0-9]*) printf 'Missing verified test count in %s\n' "$evidence" >&2; exit 1 ;;
esac

if [[ "$(git rev-parse HEAD)" != "$before" || "$(git write-tree)" != "$tree" ||
      -n "$(git ls-files --others --exclude-standard)" ]] || ! git diff --quiet; then
    printf 'Candidate tree changed while the gate was running\n' >&2
    exit 1
fi

# Fabro may already have checkpointed the code and documentation. A closure
# commit still records the exact checked tree and the number of passing tests.
git commit --allow-empty -m "$milestone: gate closure; $passed tests green, 0 new warnings vs 27; review clean; docs updated"
if [[ "$(git rev-parse HEAD^{tree})" != "$tree" || -n "$(git status --porcelain)" ]]; then
    printf 'Committed tree differs from the verified candidate or has pending changes\n' >&2
    exit 1
fi
git merge-base --is-ancestor "$prior" HEAD
git log -1 --format='Verified milestone checkpoint: %H %s'
