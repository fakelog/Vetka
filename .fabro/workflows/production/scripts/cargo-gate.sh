#!/usr/bin/env bash
# Deterministic Cargo verification gate (no LLM). Used by the milestone
# Cargo Verification Gate node (goal_gate=true).
# Exits 0 ONLY when ALL of:
#   cargo fmt --all -- --check            -> exit 0
#   cargo check --workspace --locked --features ldap  warning count <= 27 (0 new)
#   cargo test --workspace --locked --features ldap  -> 0 failures
# Skipped tests are NEVER reported as passed.
set -euo pipefail

REPO="$(cd "$(dirname "$0")/../../../.." && pwd)"
cd "$REPO"
export RUSTFLAGS="-D warnings"
fail=0
note() { printf '[cargo-gate] %s\n' "$1"; }

BASELINE_WARNINGS=27

# 1. fmt
note "cargo fmt --all -- --check"
if cargo fmt --all -- --check >/tmp/cargo-fmt.out 2>&1; then
    note "fmt: clean (exit 0)"
else
    note "fmt: DIFFS PRESENT (exit $?)"
    cat /tmp/cargo-fmt.out
    fail=1
fi

# 2. check warning count vs baseline
note "cargo check --workspace --locked --features ldap"
check_out="$(cargo check --workspace --locked --features ldap 2>&1 || true)"
check_exit=$?
# count actual warning lines (lib + any test/other targets), excluding the summary "warning: " count line nuance
warn_lines="$(printf '%s\n' "$check_out" | grep -c '^warning:' || true)"
note "check exit=$check_exit  '^warning:' lines=$warn_lines  baseline=$BASELINE_WARNINGS"
if [[ $check_exit -ne 0 ]]; then
    note "cargo check had ERRORS"
    printf '%s\n' "$check_out" | grep '^error' | head -40
    fail=1
fi
if [[ $warn_lines -gt $BASELINE_WARNINGS ]]; then
    note "NEW WARNINGS: $warn_lines vs baseline $BASELINE_WARNINGS"
    printf '%s\n' "$check_out" | grep '^warning:' | head -60
    fail=1
fi

# 3. test: 0 failures. Skipped != passed.
note "cargo test --workspace --locked --features ldap"
test_out="$(cargo test --workspace --locked --features ldap 2>&1 || true)"
test_exit=$?
printf '%s\n' "$test_out" | grep 'test result:' || true
fail_count="$(printf '%s\n' "$test_out" | sed -n 's/.*test result: \([0-9]*\) passed.* \([0-9]*\) failed.*/\2/p' | awk '{s+=$1} END {print s+0}')"
# also count a plain 'failed;' form
fail_count2="$(printf '%s\n' "$test_out" | sed -n 's/.*test result: \([0-9]*\) passed; \([0-9]*\) failed.*/\2/p' | awk '{s+=$1} END {print s+0}')"
fails=$(( fail_count + fail_count2 ))
note "test exit=$test_exit  aggregated_failures=$fails"
if [[ $test_exit -ne 0 ]] || [[ $fails -gt 0 ]]; then
    note "TEST FAILURES PRESENT (skipped tests are NOT counted as passed)"
    printf '%s\n' "$test_out" | grep -E 'FAILED|panicked|test result:' | head -40
    fail=1
fi

if [[ $fail -eq 0 ]]; then
    note "cargo gate PASSED (fmt clean, $warn_lines warnings <= $BASELINE_WARNINGS, $fails test failures)"
    exit 0
fi
note "cargo gate FAILED"
exit 1
