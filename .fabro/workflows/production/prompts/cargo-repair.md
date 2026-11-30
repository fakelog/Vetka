The Cargo Verification Gate command node failed for this milestone. The gate
runs: cargo fmt --all -- --check; cargo check --workspace --locked --features
ldap (count '^warning:' vs 27); cargo test --workspace --locked --features
ldap (0 failures, and skipped tests are NOT counted as passed).

Inspect the actual script output (.fabro/workflows/production/scripts/
cargo-gate.sh) and the cargo output it captured. Fix only the defect the
evidence points to, within the files this milestone owns. Prefer wiring a
dead symbol into a live demo/prod path over #[allow] (the M3 5ae6bb4
pattern). Do not hide real warnings. Do not revert prior milestone content.

After your fix the gate node will be re-run by the engine. If the gate still
cannot pass without touching another owner's file or reverting prior work,
report the owed defect with evidence — never fake a pass.

Use English; report user-facing notes in Russian.
