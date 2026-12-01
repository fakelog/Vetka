# M10 milestone scope

M10 begins after the M9 gate closure is on HEAD ancestry.

Scope and dependencies:
- milestone = M10
- prior_commit = the landed M9 commit (verify on the tree).
- owned files (NEW only; m8/m9 scaffolding already present is M8/M9-owned, do not
  reimplement — only extend where the M10 acceptance needs it):
  A = src/infra/ldap/mod.rs + src/infra/ldap/client.rs + src/domain/domain.rs
  (discovery model) + src/domain/move.rs (referral surface) + tests. Real-provider
  hardening: flagged lab-DC e2e harness (skip-not-fail), typed DirectoryError
  taxonomy wiring (partial-result/unknown-outcome, no-error-flattening), demo
  discovery surface (catalog DC list + site attribute read), referral model
  surfaced-not-dropped.
  B = src/app/session.rs + src/ui/dialogs/auth (render surface only). Auth demo
  path wiring (auth_view fields -> existing login_sso/auth/auth_mut session
  surface so the row is demo-qualified); env-gated inert-until-gated TLS
  prerequisite refusal naming the prerequisite (AGENTS.md §7) — never a silent
  pass; real Kerberos/TLS stay lab-gated partial.
  C = src/ui/accessibility.rs + src/app/packaging/{mod,windows,rpm,install,
  offline}.rs + src/infra/demo/mod.rs (live demo-path wiring for a11y renderer +
  packaging markers). Demo-path reachability assertions for each packaging marker
  and the a11y renderer focus order in the demo constructor; i18n catalog + locale
  count already demo-wired (M8).
- cargo gate: cargo test --workspace --locked --features ldap 0 failures;
  cargo fmt --all -- --check exit 0; 0 new warnings vs 27.
- Append NEW methods to app/ports.rs only; never reorder M4-M9 code.
- Docs node: progress.md M10 DONE + feature-matrix M10 rows (real provider
  hardening, auth demo wiring, TLS prerequisite naming, discovery surface,
  referral model, a11y/packaging demo-wiring) + roadmap M10 line; handoff next =
  M11 planning (out-of-scope separate products: GPO editor/DNS/sites&replication/
  forest trusts/Entra ID/MECM console/AD Recycle Bin & fine-grained password
  policies — tracked, never started).

Do NOT modify application source yourself. Do NOT run the cargo gate yourself.
Use English; report user-facing notes in Russian.
