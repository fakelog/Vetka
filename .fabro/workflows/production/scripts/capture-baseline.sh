#!/usr/bin/env bash
# Resolve verified milestone checkpoints on HEAD's ancestry.
set -euo pipefail

repo="$(cd "$(dirname "$0")/../../../.." && pwd)"
cd "$repo"

closure() {
    local milestone="$1"
    local pattern="^${milestone}: .+; [0-9]+ tests green, 0 new warnings vs 27(;|$)"
    git log --format='%H %s' HEAD | awk -v pattern="$pattern" '
        { hash = $1; sub(/^[^ ]+ /, "") }
        $0 ~ pattern && !found { print hash; found = 1 }
    '
}

active() {
    local milestone
    for milestone in m5 m6 m7 m8 m9; do
        if [[ -z "$(closure "$milestone")" ]]; then
            printf '%s\n' "$milestone"
            return
        fi
    done
    printf 'complete\n'
}

requested="${1:?milestone required}"
if [[ "$requested" == --active ]]; then
    active
    exit
fi
if [[ "$requested" == --next || "$requested" == --advance ]]; then
    # Re-plan (issue #3): after a milestone closes, which milestone is now
    # active? Scan the roadmap dynamically (beyond M5-M9 too).
    active
    exit
fi
if [[ "$requested" == --expect-active ]]; then
    requested="${2:?expected milestone required}"
    current="$(active)"
    if [[ "$current" != "$requested" ]]; then
        printf '[baseline] expected %s but the first open milestone is %s\n' "$requested" "$current" >&2
        exit 1
    fi
fi

case "$requested" in
    m5) dependency=m4 ;;
    m6) dependency=m5 ;;
    m7) dependency=m6 ;;
    m8) dependency=m7 ;;
    m9) dependency=m8 ;;
    *) printf '[baseline] unknown milestone %s\n' "$requested" >&2; exit 1 ;;
esac

# A feature-only commit, a commit on an unmerged branch, and a matching
# commit body are each insufficient.
prior="$(closure "$dependency")"
if [[ -z "$prior" ]]; then
    printf '[baseline %s] dependency not satisfied: no %s gate closure on HEAD ancestry\n' "$requested" "$dependency" >&2
    exit 1
fi
printf '[baseline %s] resolved prior checkpoint: %s\n' "$requested" "$prior" >&2
printf '%s\n' "$prior"
