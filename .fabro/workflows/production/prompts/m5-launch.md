Launch the M5 gate-closure child workflow (milestones/milestone.fabro).

M5 is the ACTIVE milestone: its feature work is committed (94923fa) but the
exit gate is OPEN (cargo check lib warnings ≈42, ≈+14 new vs the 27 baseline).
M5 must be closed before M6 can start.

Pass to the child context:
- milestone = M5
- prior_commit = the landed M5 feature commit (verify on the tree, do not
  trust a stale hash)
- owned files: A = src/domain/security.rs + src/ui/properties/security.rs +
  src/app/operations/access.rs; B = src/domain/effective_access.rs +
  src/ui/properties/effective_access.rs + a NEW method on src/app/ports.rs;
  C = src/ui/dialogs/delegation.rs + src/app/operations/delegate.rs +
  src/domain/delegation.rs; D = src/domain/adminsd.rs +
  src/app/operations/protect.rs (refusal surfaced through an AppEffect that
  A's renderer reads — D must NOT edit A's file).
- cargo gate: cargo test --workspace --locked --features ldap 0 failures;
  cargo fmt --all -- --check exit 0; 0 new warnings vs 27.
- The known M5 red: the inward layer boundary violation in
  src/ui/properties/effective_access.rs (ui/properties depending on domain)
  must be cleared as part of gate closure.
- The owed M5 docs update (progress.md M5 DONE + feature-matrix M5 rows vs
  M4 baseline + roadmap M5 line) is the Docs node's job.

Do NOT modify application source code yourself (the child implementers do).
Do NOT execute the child cargo gate yourself (the child Integrate node does).
Do NOT resume the abandoned wip/m5-warning-fix-unverified branch — re-derive
from the clean tree.

Use English; report user-facing notes in Russian.
