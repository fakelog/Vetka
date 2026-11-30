#!/usr/bin/env bash
# Run the milestone gate or the build/test floor used before independent re-review.
set -euo pipefail

script_dir="$(cd "$(dirname "$0")" && pwd)"
cd "$script_dir/../../../.."
mode="${1:-gate}"
case "$mode" in
    gate|verify) ;;
    *) printf 'Unknown Cargo gate mode: %s\n' "$mode" >&2; exit 2 ;;
esac

logs="$(mktemp -d "${TMPDIR:-/tmp}/vetka-cargo-${mode}.XXXXXX")"
note() { printf '[cargo-%s] %s\n' "$mode" "$*"; }
note "Cargo outputs: $logs"
export CARGO_TERM_COLOR=never

status=0
run_cargo() {
    local name="$1" result
    shift
    note "cargo $*"
    if cargo "$@" >"$logs/$name.out" 2>&1; then
        return 0
    else
        result=$?
    fi
    note "$name exited $result"
    tail -n 80 "$logs/$name.out"
    if (( status == 0 )); then status=$result; fi
}
reject() {
    note "$*"
    if (( status == 0 )); then status=1; fi
}

run_cargo fmt fmt --all -- --check
run_cargo check check --workspace --locked --features ldap
run_cargo all-targets check --workspace --locked --features ldap --all-targets
if grep -Eq '^error(\[[^]]+\])?:' "$logs/check.out" "$logs/all-targets.out"; then
    reject "Cargo check reported compile errors"
fi

if [[ "$mode" == gate ]]; then
    baseline="$script_dir/cargo-gate-baseline.txt"
    warning_count="$(awk '/^warning:/ { count++ } END { print count+0 }' "$logs/check.out")"
    note "check warnings=$warning_count baseline=27"
    if (( warning_count > 27 )); then
        reject "Warning count exceeds the accepted M4 baseline"
    fi
    if [[ ! -s "$baseline" ]]; then
        reject "M4 warning-identity baseline missing: $baseline"
    else
        LC_ALL=C sort "$baseline" >"$logs/baseline.txt"
        awk '/^warning:/ && !/^warning: `[^`]+` .* generated [0-9]+ warnings?([ (]|$)/' \
            "$logs/check.out" | LC_ALL=C sort >"$logs/warnings.txt"
        LC_ALL=C comm -13 "$logs/baseline.txt" "$logs/warnings.txt" >"$logs/new-warnings.txt"
        if [[ -s "$logs/new-warnings.txt" ]]; then
            reject "NEW WARNING IDENTITIES"
            cat "$logs/new-warnings.txt"
        fi
    fi
fi

run_cargo test test --workspace --locked --features ldap -- --show-output
# libtest reports environment-gated early returns as passed. These two suites
# emit explicit skip markers, so report them separately from genuine passes.
if totals="$(awk '
    /^test result: (ok|FAILED)\. [0-9]+ passed; [0-9]+ failed; [0-9]+ ignored;/ {
        suites++; passed += $4; failed += $6; ignored += $8
        for (i = 10; i < NF; i++) {
            if ($(i+1) == "skipped;") skipped += $i
            if ($(i+1) == "measured;") measured += $i
        }
    }
    /^skipping ldap_open_reads_rootdse_in_isolated_lab: VETKA_LDAP_(URL|BIND) not set$/ ||
    /^VETKA_LDAP_URL not set — skipping isolated-lab test$/ { lab_skipped++ }
    END {
        if (!suites || passed < lab_skipped) exit 1
        printf "%d %d %d %d %d\n", passed-lab_skipped, failed, ignored, skipped+lab_skipped, measured
    }
' "$logs/test.out")"; then
    read -r passed failed ignored skipped measured <<< "$totals"
    note "passed=$passed failed=$failed ignored=$ignored skipped=$skipped measured=$measured"
    if (( failed != 0 )); then reject "TEST FAILURES PRESENT"; fi
    if (( passed == 0 && failed == 0 )); then reject "No tests executed"; fi
else
    reject "No valid test harness results"
fi

if (( status != 0 )); then
    note "FAILED"
    exit "$status"
fi
note "PASSED"
