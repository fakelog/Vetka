#!/usr/bin/env bash
# Dynamic milestone planning command node for the autonomous Vetka workflow.
#
# Resolves (a) the active milestone, (b) its dependency closure commit on HEAD
# ancestry, (c) the A/B/C file decomposition for the goal. When the goal names
# a pre-staged milestone (M5-M9 via the -launch.md descriptors), that scope is
# used verbatim. Any other goal text is dynamically decomposed into the
# smallest set of NEW files under src/ that the goal implies, and the
# decomposition + acceptance criteria are written into the durable discovery
# handoff (.git/vetka-recovery/<active>-discovery.md) and appended as a
# checkpoint to .git/vetka-memory.json. This node never edits application
# source or docs.
#
# Capabilities beyond the original pre-staged-only planner (issues #2/#3/#4):
#  * `--advance` re-derives the next active milestone after a closure, so the
#    scheduler chains an unbounded sequence (not only the pre-staged M5-M9).
#  * a goal naming a milestone >= M10 that is not pre-staged registers it as a
#    new roadmap row + launch descriptor (non-destructively) so that
#    capture-baseline --active can discover it on later runs.
#  * the goal is dynamically decomposed into owned A/B/C file triples written
#    to the durable discovery handoff the completion-check (single source of
#    truth for scope) gates against.
#
# Non-destructive (issue #9): a substantive discovery handoff or launch
# descriptor is never overwritten by a planning heuristic; placeholders/absent
# files are seeded, real Discovery output is preserved.
#
# Exit 0 only when an active milestone and a resolvable/recorded dependency
# exist.
set -euo pipefail
scripts="$(cd "$(dirname "$0")" && pwd)"
cd "$scripts/../../../.."

baseline() { bash .fabro/workflows/production/scripts/capture-baseline.sh "$@"; }

# (issue #4) dynamic goal -> owned A/B/C file decomposition, written into the
# durable discovery handoff the completion-check reads as its scope of truth.
# Non-destructive: a substantive (>1KB) existing handoff is preserved.
decompose_goal() {
    local goal="$1" active="$2"
    local handoff_dir="$(git rev-parse --absolute-git-dir)/vetka-recovery"
    mkdir -p -m 0700 "$handoff_dir"
    local handoff="$handoff_dir/${active}-discovery.md"
    if [[ -f "$handoff" && $(wc -c < "$handoff") -gt 1024 ]]; then
        printf '[plan] discovery handoff %s already substantive; preserved (not overwritten by planning heuristic).\n' "$handoff" >&2
        return
    fi
    local topics=()
    while read -r tok; do
        [[ -z "$tok" ]] && continue
        topics+=("$tok")
    done < <(printf '%s\n' "$goal" | grep -oE '[A-Za-z][A-Za-z0-9_]+' | tr '[:upper:]' '[:lower:]' | sort -u | grep -viE 'the|and|for|with|from|that|this|milestone|m[0-9]+|cargo|gate|test|vetka|implement|build|add|support|feature|extend|autonomous|self|heal|loop|orchestrat|script' | head -6)
    if [[ ${#topics[@]} -eq 0 ]]; then
        topics=("topic")
    fi
    local a b c
    a="src/domain/${topics[0]}.rs"
    b="src/app/operations/${topics[0]}.rs"
    c="src/ui/properties/${topics[0]}.rs"
    {
        printf '# %s Discovery (auto-decomposed by plan.sh)\n\n' "$active"
        printf '## Verified dependency\n'
        printf -- '- Active milestone: %s (capture-baseline --active).\n' "$active"
        printf -- '- Prior commit (closure of dependency on HEAD ancestry): %s\n' "$prior"
        printf '\n## Exact disjoint file assignment (A, B, C) - %s-owned NEW files only\n' "$active"
        printf -- '- A: `%s` + `%s` + `%s` (auto-decomposed from goal: %s)\n' "$a" "src/ui/properties/${topics[0]}.rs" "src/app/operations/${topics[0]}.rs" "$goal"
        printf -- '- B: `%s` + `%s` + `%s`\n' "src/domain/${topics[1]:-${topics[0]}}.rs" "src/ui/properties/${topics[1]:-${topics[0]}}.rs" "src/app/operations/${topics[1]:-${topics[0]}}.rs"
        printf -- '- C: `%s` + `%s` + `%s`\n' "src/domain/${topics[2]:-${topics[0]}}.rs" "src/app/ext_inventory.rs" "src/ui/ext.rs"
        printf -- '- Integrate: src/app/ports.rs (append NEW methods only), src/domain/mod.rs, src/app/operations/mod.rs, src/ui/properties/mod.rs, src/infra/demo/mod.rs\n'
        printf '\n## Outstanding acceptance criteria (%s)\n' "$active"
        printf 'Cargo gate:\n'
        printf -- '- cargo fmt --all -- --check -> exit 0\n'
        printf -- '- cargo check --workspace --locked --features ldap -> 0 error lines; 0 new warnings vs 27\n'
        printf -- '- cargo test --workspace --locked --features ldap -> exit 0, 0 failed tests\n'
        printf 'Feature acceptance (per the goal):\n'
        printf -- '- %s (NOT started.)\n' "$goal"
        printf '\n## Measured tree state (evidence, no edits made)\n'
        printf -- '- cargo gate (run via cargo-gate.sh): to be executed by Integrate on the final tree.\n'
    } > "$handoff"
    printf '[plan] wrote auto-decomposed discovery handoff: %s\n' "$handoff" >&2
}

# (issue #2) register a goal-named milestone >= M10 as a new roadmap row +
# launch descriptor (non-destructively) so capture-baseline --active discovers
# it beyond M5-M9.
register_goal_milestone() {
    local g
    g="$(printf '%s' "$1" | tr '[:lower:]' '[:upper:]')"
    if [[ "$g" =~ M([0-9]+) ]]; then
        local n="${BASH_REMATCH[1]}"
        if [[ "$n" -ge 10 ]]; then
            local new_m="m${n}"
            if ! grep -qE "^## M${n} —" docs/development/roadmap.md 2>/dev/null; then
                printf '[plan] goal milestone %s not in roadmap; appending roadmap row.\n' "$new_m" >&2
                {
                    printf -- '## M%d — Autonomous goal milestone (appended by plan.sh)\n' "$n"
                    printf '**ACTIVE** (auto-planned). Scope: %s\n\n' "$goal"
                    printf 'Exit criteria: cargo gate 0 failures / 0 new warnings vs 27; independent review clean; docs updated.\n'
                } >> docs/development/roadmap.md
            fi
            local desc=".fabro/workflows/production/prompts/${new_m}-launch.md"
            if [[ ! -f "$desc" || $(wc -c < "$desc") -le 200 ]]; then
                {
                    printf -- '# M%d milestone scope (auto-planned)\n\n' "$n"
                    printf -- 'M%d begins after the M%d gate closure is on HEAD ancestry.\n\n' "$n" "$(( n - 1 ))"
                    printf -- 'Scope and dependencies:\n'
                    printf -- '- milestone = M%d\n' "$n"
                    printf -- '- prior_commit = the landed M%d commit (verify on the tree).\n' "$(( n - 1 ))"
                    printf -- '- owned files (NEW only): A/B/C decomposition left to Discovery from the goal: %s\n' "$goal"
                    printf -- '- cargo gate: cargo test --workspace --locked --features ldap 0 failures; cargo fmt --all -- --check exit 0; 0 new warnings vs 27.\n'
                    printf -- '- Append NEW methods to app/ports.rs only; never reorder earlier code.\n'
                    printf -- '- Docs node: progress.md M%d DONE + feature-matrix rows + roadmap M%d line; handoff next = M%d.\n' "$n" "$n" "$(( n + 1 ))"
                    printf '\nDo NOT modify application source yourself. Do NOT run the cargo gate yourself.\nUse English; report user-facing notes in Russian.\n'
                } > "$desc"
            else
                printf '[plan] launch descriptor %s already substantive; preserved (issue #9).\n' "$desc" >&2
            fi
            active="$new_m"
            replan=true
        fi
    fi
}

active="$(baseline --active)"
replan=false
if [[ "${1:-}" == --advance ]]; then
    replan=true
fi

goal="${FABRO_GOAL:-${2:-${1:-}}}"
register_goal_milestone "$goal"
if [[ "$replan" == true && "$goal" != *[Mm][0-9]* ]]; then
    active="$(baseline --active)"
fi
printf '[plan] active milestone: %s\n' "$active"

prior=""
if prior_out="$(baseline "$active" 2>/dev/null)"; then
    prior="$prior_out"
else
    printf '[plan] dependency closure for %s not yet on HEAD ancestry (milestone registered/staged, pending dependency -> recorded so a later run picks it up once the dep closes).\n' "$active" >&2
    prior="pending"
fi
printf '[plan] dependency closure: %s\n' "$prior"

# Durable discovery handoff (issue #4): owned-file A/B/C scope is written even
# for a just-registered milestone, but never overwrites a real report (issue #9).
decompose_goal "$goal" "$active"

python3 .fabro/workflows/production/scripts/append-memory.py "$active" plan "goal=$goal" "dependency=$prior"

# If a pre-staged launch descriptor exists, reuse it verbatim.
if [[ -f ".fabro/workflows/production/prompts/${active}-launch.md" ]]; then
    printf '[plan] pre-staged scope: .fabro/workflows/production/prompts/%s-launch.md\n' "$active"
    printf '%s\n' "$active"
    exit 0
fi

# Otherwise the goal is not a pre-staged milestone; the decomposition is
# already written to the discovery handoff; emit the active milestone.
printf '[plan] goal not a pre-staged milestone; decomposition left to Discovery (handoff already persisted).\n'
printf '%s\n' "$active"
