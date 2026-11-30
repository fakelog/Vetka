Launch the M8 child workflow (milestones/milestone.fabro). M8 runs ONLY after
the M7 commit landed (verify on the tree first).

Pass to the child context:
- milestone = M8
- prior_commit = the landed M7 commit (verify on the tree).
- owned files (NEW only): A = src/app/matrix.rs + src/app/load.rs +
  src/ui/accessibility.rs + src/i18n.rs + src/app/corporate_config.rs
  (version/role matrix, load harness, a11y — keyboard nav + visible focus +
  contrast tied to design-system tokens, localization catalog, corporate
  config); B = src/packaging/windows.rs + src/packaging/rpm.rs +
  src/packaging/install.rs + src/packaging/offline.rs (signed Windows package +
  signed RPM + install/update/rollback + offline packages; demo-path signature
  marker stub, no real key); C = src/app/clean_machine.rs +
  src/app/safety_invariants.rs (clean-machine reference comparison + four
  safety invariants each with a refusing path that names the violated
  invariant: no data loss / no secret disclosure / no false-successful write /
  no blocking divergence — never a silent pass).
- cargo gate: cargo test --workspace --locked --features ldap 0 failures;
  cargo fmt --all -- --check exit 0; 0 new warnings vs 27.
- Append NEW methods to app/ports.rs only; never reorder M4-M7 code.
- Docs node: progress.md M8 DONE + feature-matrix M8 rows + roadmap M8 line;
  handoff next = M9.

Do NOT modify application source yourself. Do NOT run the cargo gate yourself.
Use English; report user-facing notes in Russian.
