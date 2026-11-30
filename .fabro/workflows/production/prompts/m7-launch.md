Launch the M7 child workflow (milestones/milestone.fabro). M7 runs ONLY after
the M6 commit landed (verify on the tree first).

Pass to the child context:
- milestone = M7
- prior_commit = the landed M6 commit (verify on the tree).
- owned files (NEW only): A = src/domain/laps.rs + src/ui/properties/laps.rs +
  src/app/operations/laps.rs (LAPS tab: read/copy/expiry/expire-now;
  encrypted-variant rights); B = src/domain/bitlocker.rs +
  src/ui/properties/bitlocker.rs + src/app/operations/bitlocker.rs (BitLocker
  Recovery Password Viewer: multi-key, first-8-chars search, forest,
  delegated-operator refusal naming the operator); C = src/domain/ext.rs +
  src/app/ext_inventory.rs + src/ui/ext.rs (EXT inventory: displaySpecifiers/
  taskpads/Exchange pages/corporate commands; each mandatory extension = real
  tested scenario OR explicit gap-with-owner; component-failure isolation
  wrapper so one failing extension does not break the window).
- cargo gate: cargo test --workspace --locked --features ldap 0 failures;
  cargo fmt --all -- --check exit 0; 0 new warnings vs 27.
- Append NEW methods to app/ports.rs only; never reorder M4-M6 code.
- Docs node: progress.md M7 DONE + feature-matrix LAPS/BitLocker/EXT rows +
  roadmap M7 line; handoff next = M8.

Do NOT modify application source yourself. Do NOT run the cargo gate yourself.
Use English; report user-facing notes in Russian.
