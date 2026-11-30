#!/usr/bin/env bash
# Exercise the gate scripts against stubbed Cargo and an isolated Git history.
set -euo pipefail

production="$(cd "$(dirname "$0")" && pwd)"
temp="$(mktemp -d)"
trap 'rm -rf -- "$temp"' EXIT
repo="$temp/repo"
scripts="$repo/.fabro/workflows/production/scripts"
mkdir -p "$scripts" "$temp/bin"
cp "$production"/{cargo-gate.sh,cargo-verify.sh,cargo-gate-baseline.txt,capture-baseline.sh,commit-milestone.sh} "$scripts"

cat > "$temp/bin/cargo" <<'FAKE'
#!/usr/bin/env bash
case "${CARGO_SCENARIO:-clean}:$*" in
    fmt_diff:fmt*) echo "Diff in src/main.rs"; exit 1 ;;
    compile_error:check*) echo 'error[E0425]: cannot find value'; exit 101 ;;
    all_targets_error:*--all-targets) echo 'error[E0425]: cannot find value'; exit 101 ;;
    new_warning:check*) echo 'warning: unexpected warning'; exit 0 ;;
    duplicate_warning:check*)
        printf '%s\n' 'warning: method `submit` is never used' 'warning: method `submit` is never used'
        exit 0 ;;
    accepted_warning:check*)
        echo 'warning: method `submit` is never used'
        echo 'warning: `vetka` (lib) generated 1 warning'
        exit 0 ;;
    test_failure:test*) echo 'test result: FAILED. 2 passed; 1 failed; 0 ignored;'; exit 101 ;;
    test_compile_failure:test*) echo 'error: cannot compile tests'; exit 101 ;;
    empty_tests:test*) exit 0 ;;
    zero_tests:test*) echo 'test result: ok. 0 passed; 0 failed; 0 ignored;'; exit 0 ;;
esac
if [[ "$1" == test ]]; then
    echo 'skipping ldap_open_reads_rootdse_in_isolated_lab: VETKA_LDAP_URL not set'
    echo 'VETKA_LDAP_URL not set — skipping isolated-lab test'
    echo 'test result: ok. 5 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out;'
fi
FAKE
chmod +x "$temp/bin/cargo"
export PATH="$temp/bin:$PATH"
export TMPDIR="$temp"

assert_command() {
    local scenario="$1" expected_status="$2" evidence="$3" actual_status=0
    shift 3
    CARGO_SCENARIO="$scenario" "$@" >"$temp/output" 2>&1 || actual_status=$?
    if [[ "$actual_status" != "$expected_status" ]] || ! grep -Fq -- "$evidence" "$temp/output"; then
        printf 'FAIL %s: expected status %s, got %s\n' "$scenario" "$expected_status" "$actual_status"
        cat "$temp/output"
        exit 1
    fi
    printf 'PASS %s\n' "$scenario"
}
for script in cargo-gate.sh cargo-verify.sh; do
    assert_command clean 0 'passed=3 failed=0 ignored=1 skipped=2' bash "$scripts/$script"
    assert_command fmt_diff 1 'fmt exited 1' bash "$scripts/$script"
    assert_command compile_error 101 'check exited 101' bash "$scripts/$script"
    assert_command all_targets_error 101 'all-targets exited 101' bash "$scripts/$script"
    assert_command test_failure 101 'TEST FAILURES PRESENT' bash "$scripts/$script"
    assert_command test_compile_failure 101 'No valid test harness results' bash "$scripts/$script"
    assert_command empty_tests 1 'No valid test harness results' bash "$scripts/$script"
    assert_command zero_tests 1 'No tests executed' bash "$scripts/$script"
done
assert_command new_warning 1 'NEW WARNING IDENTITIES' bash "$scripts/cargo-gate.sh"
assert_command duplicate_warning 1 'NEW WARNING IDENTITIES' bash "$scripts/cargo-gate.sh"
assert_command accepted_warning 0 'PASSED' bash "$scripts/cargo-gate.sh"
mv "$scripts/cargo-gate-baseline.txt" "$temp/accepted-baseline.txt"
assert_command missing_baseline 1 'M4 warning-identity baseline missing' bash "$scripts/cargo-gate.sh"
mv "$temp/accepted-baseline.txt" "$scripts/cargo-gate-baseline.txt"

cd "$repo"
git init -q -b main
git config user.name 'Vetka gate test'
git config user.email 'gate-test@vetka.invalid'
git config commit.gpgsign false
git commit -q --allow-empty -m 'm4: baseline; 117 tests green, 0 new warnings vs 27'
assert_command m5 0 "$(git rev-parse HEAD)" bash "$scripts/capture-baseline.sh" m5
git commit -q --allow-empty -m 'm5: landed feature' -m 'm5: claim in body; 14 tests green, 0 new warnings vs 27'
assert_command m6_feature_only 1 'dependency not satisfied' bash "$scripts/capture-baseline.sh" m6
git switch -qc unmerged
git commit -q --allow-empty -m 'm5: unreachable closure; 14 tests green, 0 new warnings vs 27'
git switch -q main
assert_command m6_unmerged 1 'dependency not satisfied' bash "$scripts/capture-baseline.sh" m6
assert_command m5_active 0 'm5' bash "$scripts/capture-baseline.sh" --active
assert_command m6_early 1 'expected m6 but the first open milestone is m5' bash "$scripts/capture-baseline.sh" --expect-active m6
assert_command new_warning 1 'NEW WARNING IDENTITIES' bash "$scripts/commit-milestone.sh"
assert_command m6_after_failed_gate 1 'dependency not satisfied' bash "$scripts/capture-baseline.sh" m6
assert_command clean 0 'm5: gate closure; 3 tests green, 0 new warnings vs 27' bash "$scripts/commit-milestone.sh"
assert_command m6 0 "$(git rev-parse HEAD)" bash "$scripts/capture-baseline.sh" m6
assert_command m6_active 0 'm6' bash "$scripts/capture-baseline.sh" --active
assert_command m5_already_closed 1 'expected m5 but the first open milestone is m6' bash "$scripts/capture-baseline.sh" --expect-active m5
assert_command m7_missing 1 'dependency not satisfied' bash "$scripts/capture-baseline.sh" m7
assert_command unknown 1 'unknown milestone' bash "$scripts/capture-baseline.sh" m99
