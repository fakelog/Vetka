Launch the M6 child workflow (milestones/milestone.fabro). M6 runs ONLY after
the M5 gate has closed and its commit landed (verify on the tree first).

Pass to the child context:
- milestone = M6
- prior_commit = the landed M5 gate-closure commit (verify on the tree).
- owned files (NEW only; earlier files committed by launch time): A =
  src/domain/domain.rs + src/ui/properties/domain.rs + src/app/operations/fsmo.rs
  (RID/PDC/Infrastructure transfer with confirm naming the target role; forest
  roles Schema/Domain-Naming surfaced as not-in-this-milestone, never silently
  dropped); B = src/domain/rodc.rs + src/ui/properties/rodc.rs +
  src/app/operations/rodc.rs (RODC pre-create, PRP allow/deny cache +
  cached/Authenticated list, pre-fill cache, decommission wizard branches — not
  a plain delete); C = src/app/operations/metadata_cleanup.rs (platform
  mechanism, NOT plain LDAP delete) + src/app/operations/cross_domain_move.rs
  (in-forest cross-domain move: type, rights, RID-Master both domains) +
  src/domain/move.rs.
- cargo gate: cargo test --workspace --locked --features ldap 0 failures;
  cargo fmt --all -- --check exit 0; 0 new warnings vs 27.
- Append NEW methods to app/ports.rs only; never reorder M4/M5 code.
- Docs node: progress.md M6 DONE + feature-matrix domain/DC/RODC/FSMO rows +
  roadmap M6 line; handoff next = M7.

Do NOT modify application source yourself. Do NOT run the cargo gate yourself.
Use English; report user-facing notes in Russian.
