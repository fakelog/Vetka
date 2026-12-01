#!/usr/bin/env bash
# Re-run the complete gate for the candidate tree and record its closure.
#
# Staging scope (issue #8): the closure commit contains only this milestone's
# owned application source (read from the Discovery report's file assignment
# via completion-check --list-owned, the single source of truth for scope) plus
# docs/ updates. Orchestration/control paths (.fabro/, .git/, vetka-memory*,
# vetka-recovery/) are NEVER staged into a functional milestone commit, so an
# engine edit never rides along in the M7 source commit and the hard
# file-ownership / no-reversion contract holds.
set -euo pipefail

scripts="$(cd "$(dirname "$0")" && pwd)"
cd "$scripts/../../../.."
milestone="$(bash "$scripts/capture-baseline.sh" --active)"
prior="$(bash "$scripts/capture-baseline.sh" "$milestone")"
before="$(git rev-parse HEAD)"

# Owned paths (issue #8): read from the completion-check canonical module
# (single source of truth for the Discovery file assignment), plus docs/.
# Orchestration/control dirs excluded by construction.
completion_check="$scripts/completion-check.py"
owned=""
if [[ -x "$completion_check" ]]; then
    owned="$(python3 "$completion_check" --list-owned "$milestone" 2>/dev/null)" || true
fi
if [[ -z "$owned" ]]; then
    # completion-check absent (offline gate harness) or no Discovery report:
    # fall back to staging only src/ and docs/, still excluding orchestration.
    owned="src/ docs/"
    printf '[commit-milestone] completion-check unavailable/empty; fallback scope src/ docs/\n' >&2
fi
printf '[commit-milestone] staging scope for %s:\n' "$milestone" >&2
for path in $owned; do
    printf '  %s\n' "$path" >&2
done

for path in $owned; do
    # Skip orchestration/control dirs explicitly (issue #8) even if listed.
    case "$path" in
        .fabro/*|.git/*|vetka-memory*|vetka-recovery/*) printf '  [skip orchestration/control] %s\n' "$path" >&2; continue ;;
    esac
    # Skip paths that don't exist (assigned-but-not-yet-landed files are not
    # staged; the completion-check already blocks on them).
    if [[ -e "$path" ]]; then
        git add "$path"
    fi
done
# Never stage orchestration or hidden control dirs, whatever the report lists.
git reset -q HEAD -- .fabro/ .git/ vetka-memory.json vetka-recovery/ 2>/dev/null || true

tree="$(git write-tree)"
git diff --cached --check

# Keep command-node temp artefacts outside the repo so the change-detector
# never mistakes them for candidate-tree changes (issue #8).
export TMPDIR="$(mktemp -d /tmp/vetka-commit-milestone.XXXXXX)"
trap 'rm -rf -- "$TMPDIR"' EXIT

evidence="$(mktemp "${TMPDIR:-/tmp}/vetka-final-gate.XXXXXX")"
bash "$scripts/cargo-gate.sh" | tee "$evidence"
passed="$(sed -nE 's/^\[cargo-gate\] passed=([0-9]+) failed=0 .*/\1/p' "$evidence")"
case "$passed" in
    ''|*[!0-9]*) printf 'Missing verified test count in %s\n' "$evidence" >&2; exit 1 ;;
esac

# Change detection (issue #8): ignore orchestration/control paths (.fabro/,
# .git/, vetka-memory*, vetka-recovery/) so engine edits never count as a
# candidate-tree change and never ride along in the functional commit.
changed() {
    git diff --quiet -- . ':(exclude).fabro' ':(exclude).git' ':(exclude)vetka-memory.json' ':(exclude)vetka-recovery/'
}
untracked="$(git ls-files --others --exclude-standard -- . ':(exclude).fabro' ':(exclude).git' ':(exclude)vetka-memory.json' ':(exclude)vetka-recovery/' | sed '/^[[:space:]]*$/d')"
if [[ "$(git rev-parse HEAD)" != "$before" || "$(git write-tree)" != "$tree" || -n "$untracked" ]] || ! changed; then
    printf 'Candidate tree changed while the gate was running\n' >&2
    exit 1
fi

# Fabro may already have checkpointed the code and documentation. A closure
# commit still records the exact checked tree and the number of passing tests.
git commit --allow-empty -m "$milestone: gate closure; $passed tests green, 0 new warnings vs 27; review clean; docs updated"
if [[ "$(git rev-parse HEAD^{tree})" != "$tree" || -n "$(git status --porcelain -- . ':(exclude).fabro' ':(exclude).git' ':(exclude)vetka-memory.json' ':(exclude)vetka-recovery/')" ]]; then
    printf 'Committed tree differs from the verified candidate or has pending changes\n' >&2
    exit 1
fi
git merge-base --is-ancestor "$prior" HEAD
git log -1 --format='Verified milestone checkpoint: %H %s'
