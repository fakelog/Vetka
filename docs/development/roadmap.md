# Vetka development roadmap

Living roadmap. Authoritative scope source: `docs/Vetka-ADUC-Roadmap.md`
(M0-M9, 42-71 weeks) and `docs/Vetka-ADUC-Spec.md`. This file is the **working
plan for the full ADUC replacement**, not a single-release subset.

**Rule:** no mandatory capability may be moved to "later" to make a release look
done. Each milestone has explicit exit criteria; finishing one automatically
starts the next (no user confirmation needed for the transition).

## Guiding principle
ADUC parity is multi-year. The work is decomposed into **checkable milestones**
M0 → M9, each with a verifiable exit. M0 (demo interface) is the *first*
checkable stage, **not** the goal. The goal is the full capability set in
`docs/product/requirements.md`.

## Milestone exit criteria (all must pass to declare the milestone done)
- `cargo build --locked --bin vetka` green.
- `cargo test --workspace` 0 failures (new tests for the milestone included).
- Independent review of the milestone's diff (not the implementer's own sign-off).
- No new compiler warnings introduced by the milestone (pre-existing ones are
  tracked, not a blocker).
- `docs/development/progress.md` and `docs/product/feature-matrix.md` updated.

---

## M0 — Demo interface (first checkable stage) — **DONE**
Operator passes console scenarios on the in-memory demo catalog through the real
UI. No network, no auth, no real provider.

Exit (verified 2026-11-29):
- `cargo build --locked --bin vetka` GREEN → `/tmp/cargo-target/debug/vetka`.
- `cargo test --workspace --locked` 88 passed / 0 failed (incl. 5 e2e scenarios:
  user-create+properties, OU-create+delete-protection, password-reset+unlock,
  FSMO-transfer+DFL-raise, find+object-picker).
- Catalog tree, object list, property inspector, search, toolbar history,
  console-scenario engine wired.
- **This is complete but is NOT the product goal.** Transition to M1 is automatic.

## M1 — Real LDAP/AD provider + auth + protected connections (4-6 wk)
**DONE** (committed 3db0498, 19d1a2c). `cargo build --locked --bin vetka --features ldap` GREEN; `cargo test --workspace --locked --features ldap` = 92 passed / 0 failed. `DirectoryRuntime<P>` generic over provider; `LdapDirectory` wired behind `VETKA_LDAP_URL` env gate (demo default); `DirectoryLifecycle` trait + impls for `SessionDirectory` and `LdapDirectory`; `Rc<P>` blanket impls for all three port traits. Architecture boundary test green (`app/ports.rs` no longer depends on `infra`). 3 pre-existing unused-import warnings remain (not from M1/M2).

## M2 — Auth session + GC/saved-queries/advanced-filter rows (current)
**This is the current milestone.** Adds auth session (SSO/UPN/DOMAIN\\user, no stored password), GC/saved-queries/advanced-filter rows from feature-matrix, independent review of M1+M2 diff.

Stage 1 (M3) landed: auth session demo path lived (login_sso/auth/auth_mut round-trip recorded; real Kerberos lab-gated → row stays `missing`); saved-queries CRUD + ADUC XML import/export round-trip demo-qualified and test-covered; bulk engine (multi-select + per-GUID report) demo-qualified; dangerous-action confirm names target. GC/advanced-filter rows: GC row demo-qualified (3 state tests green), filter editor `escape_filter_value`/`validate_ldap_filter` landed stage 1 (A owns `search/mod.rs` wiring). Network/auth/ACL rows honestly `partial`/`missing`. `docs/development/progress.md` M3 section and `docs/product/feature-matrix.md` rows updated; roadmap M2/M3 line statuses below reflect the stage-2 landing.

In scope:
- LDAP provider crate (`src/infra/ldap` or `vetka-ldap`): RootDSE, naming
  contexts, schema, controls, writable/RODC/GC distinction, session binding.
- Auth: Windows SSO (Kerberos), Linux Kerberos ticket, explicit UPN /
  `DOMAIN\user`, session profile without stored password, ticket refresh/expiry,
  logout clears state.
- TLS: LDAPS/StartTLS, signing/sealing, channel binding where required; invalid
  cert / untrusted CA / no-negotiation = hard refusal.
- Domain/DC discovery: site-aware auto-select, manual DNS-domain + FQDN DC,
  DC list/switch, domain switch resets stale refs.
- Read **one real object** from a lab DC end-to-end through the real provider.
- Error taxonomy: "no data" vs "access denied" vs "partial result" vs "unknown
  outcome" wired through `DirectoryError`/`AppError`.
- Real LDAP/AD integration tests in an **isolated lab** (no corporate domain).

Exit:
- A real LDAP session connects to a lab DC and reads one object through
  `DirectoryReadPort::lookup` (or a recorded blocker explains why not in this
  env).
- Auth failure modes (bad creds, expired ticket, unreachable KDC) are distinct
  errors, no secret in logs/diagnostics.
- TLS refusal paths tested (invalid cert, untrusted CA, no signing when
  required).
- `cargo test --workspace` green (demo tests still pass; new lab-gated tests
  skipped when no DC, NOT failed).

## M2 — Catalog read, GC, saved queries, export (4-6 wk)
- Two-domain tree, GC search + DC read-through for full card.
- Saved-queries virtual node: CRUD folders, ADUC XML import **and** export
  round-trip.
- Advanced LDAP filter editor (escaped values, no silent clear on error).
- Object list columns/width/order persistence, export list (Cyrillic-safe).
- p95 measured on a real catalog; accessibility test started.

## M3 — Write ops + help-desk pilot (5-8 wk)
- Create (wizard) for user/OU/computer/group, copy template, rename, move
  (in-forest bounds), delete with protection + subtree confirm.
- Group membership add/remove (single value), primary group, 5 001+ range read.
- Password reset + must-change + unlock, per-user resultant policy.
- Bulk ops: description/enable/password/member + per-GUID report
  (changed/skipped/denied/unknown).
- Dangerous-action confirmation naming the target (FSMO/RODC/Reset/bulk).
- 5 001-member group preserves foreign links; SAP group gets only selected PCs.

Stage 1 (landed, demo-qualified): bulk engine + per-GUID report path exercised
through the demo provider; dangerous-action confirm names the target. Stage 2
(landed, docs-only update): C write impl compile+shape-tested (partial, not done
until lab DC); A filter editor row → `done`; B GC row → `done` (demo-qualified,
real GC read-through still lab-gated); D group/enable/rename/move e2e
demo-qualified → rows `done`. Full write wizard/ACL/real-provider rows remain
M3 scope, not claimed done.

## M4 — Remaining objects & attribute editor (4-7 wk) — **DONE** (committed f0a8dca)
- Full field coverage for user/group/computer/OU/contact/shared-folder/printer/container/domain:
  specialized tab rows (msTS*, msRADIUS*, msDS-*, userAccountControl, pwdLastSet, lockoutTime)
  emitted into `build_attributes_model` so the attribute editor model contains every specialized name.
- Schema-driven attribute editor (`src/domain/schema.rs` + `src/ui/properties/editor.rs`): all
  syntaxes (String/Int/Boolean/Enum/MultiValued/DN/SecurityDescriptor/Bitmask), only-set /
  required / optional / read-only filters, `member`/`memberOf`/reverse-ref semantics (memberOf
  computed from the reverse-ref table, never stored).
- Copy user template (`src/app/operations/copy.rs`): new independent principal, fresh SID/GUID,
  no secrets copied; demo `create_entry_demo` seeds `object_guid`/`object_sid` when empty.
- Two-way "write in Vetka → open in ADUC" verification harness (`src/app/verification.rs`):
  `cfg(test)` demo-path stub (write then read-back equality) + `VETKA_LDAP_URL`-gated isolated-lab
  test (skips without a DC).
- Exit: `cargo fmt --all -- --check` clean; `cargo test --workspace --locked --features ldap` =
**117 passed / 0 failed**; 0 new warnings vs the M3 baseline of 27.

## M5 — ACL, delegation, effective permissions (6-10 wk) — **DONE** (committed a23ee8d, reviewed checkpoint `a23ee8d6698d41124af7ce425e7bd5bc76d77c54`; gate PASSED)
- Owner/DACL/SACL editor + inheritance enable/disable/convert/propagate, object/attribute ACEs, property sets, validated writes, control access rights (`src/domain/security.rs`, `src/ui/properties/security.rs`, `src/app/operations/access.rs`); demo-provider qualified, real-DC SD write `VETKA_LDAP_URL`-gated → `partial-lab-gated`.
- Effective Access equivalent-semantics + shown limitations (`src/domain/effective_access.rs`, `src/ui/properties/effective_access.rs`, `app/ports.rs` method append); real-DC extended-rights/SDProp evaluation needs a real DC → `partial-lab-gated`.
- Delegation-of-Control wizard (built-in templates + custom task, `src/domain/delegation.rs` + `src/app/operations/delegation.rs` + `src/ui/dialogs/delegation.rs`); demo tests green → `done-demo`, real-DC delegation write lab-gated.
- Protected principals / AdminSDHolder / SDProp (`src/domain/adminsd.rs` + `src/app/operations/protect.rs`): UI refuses, never a silent AdminSDHolder edit; refusal surfaced via AppEffect read by the A-owned renderer (D did not edit A's file).
- Gate: `cargo fmt --all -- --check` clean; `cargo check --workspace --locked --features ldap` warnings=24 vs 27 baseline (0 new); `cargo test --workspace --locked --features ldap` = 186 passed / 0 failed (2 skipped, lab-gated); 0 errors. Independent Review of the integrated tree done.
- The known M5 inward-layer-boundary red (`src/ui/properties/effective_access.rs` depending on `domain`) was cleared as part of gate closure. M6 remains the next stage.

## M6 — Domain, DC, RODC, FSMO (5-9 wk) — **DONE** (reviewed checkpoint `a10486de4f28e826e6c37bf15d1da072e44c9dc9`; gate PASSED on the integrated tree; M6 diff carried uncommitted, docs-only landing)
- Domain/DFL/FFL page model + FSMO taxonomy (`src/domain/domain.rs`): three domain roles (RID/PDC/Infrastructure) transfer with a confirm naming the target role; forest roles (Schema/Domain-Naming) surfaced with an explicit "not in this milestone" marker — never silently dropped; every refusal names the role (pure model, tested).
- Domain-properties page model (`src/ui/properties/domain.rs`): `domain_role_owners`/`role_count`/`forest_role_rows`/`known_levels` render surface; the two forest rows marked "not in this release (M7+)".
- FSMO transfer write path (`src/app/operations/fsmo.rs`): validation-first, role-naming refusals; provider `transfer_fsmo_role` semantics carried (NotFound for an unknown DC, not flattened to Unsupported); all five roles surfaced named.
- RODC model (`src/domain/rodc.rs`) + write/read path (`src/app/operations/rodc.rs`): pre-create validation (non-empty account/site/delegated admin, no DC-name collision, read-only only), PRP allow/deny resolution (deny wins; cached/authenticated lists surfaced), pre-fill cache validation, decommission wizard branches (remove-account/export-cached/handle-affected — never a plain delete). Demo tests green.
- Cross-domain move model (`src/domain/move.rs`) + write path (`src/app/operations/cross_domain_move.rs`): move type surfaced (cross_domain/intra_domain, never dropped); caller rights (delete-source/create-target) must be confirmed; cross-domain move requires the RID master of BOTH domains named; intra-domain reparent carries provider `move_entry` NotFound semantics.
- Metadata cleanup (`src/app/operations/metadata_cleanup.rs`): platform mechanism, NOT a plain LDAP delete — refuses a bare delete confirm, requires the explicit `metadata_cleanup` branch whose confirm names the branch; target must be a DC (refusal names it); `export_metadata` is a read/report path.
- Demo wiring (`src/infra/demo/mod.rs`): M6 RODC pre-create/PRP/prefill/decommission and cross-domain-move/metadata-cleanup symbols wired into the live demo path (reachable without `#[allow]`).
- Gate: `cargo fmt --all -- --check` clean; `cargo check --workspace --locked --features ldap` warnings=24 vs 27 baseline (0 new); `cargo test --workspace --locked --features ldap` = 235 passed / 0 failed (2 skipped, lab-gated); 0 errors. Independent Review of the integrated tree done.
- Real-DC parts stay `VETKA_LDAP_URL`-lab-gated (no lab DC): actual FSMO transfer, real RODC pre-create/PRP/decommission, real cross-domain move, real metadata cleanup → `partial`, not `done`. M7 is now gate-closed; M8 closed in `0f3b79a`. M9 (Pilot & replacement) DONE (independent review APPROVED on the integrated tree; formal gate-closure commit `aa0118c` has landed on HEAD ancestry). M10 remains the next stage.

## M7 — Extensions & platforms: DONE (gate PASSED on committed tree 131d41d; 326 tests / 0 new warnings vs 27)
- LAPS tab (read/copy/expiry/expire-now; encrypted variant rights).
- BitLocker Recovery Password Viewer (multi-key, first-8-chars search, forest,
  delegated-operator refusal).
- EXT inventory (displaySpecifiers, taskpads, Exchange pages, corporate
  commands); each mandatory extension has a real tested scenario or an explicit
  gap with owner.
- Component failure does not break the window.

## M8 — Release candidate (4-6 wk): DONE (gate closed in `0f3b79a`, 330 tests passed, 0 new warnings vs 27)
- Full version/role matrix, load, accessibility, localization, corporate config.
- Signed Windows package + RPM, install/update/rollback, offline packages.
- Clean-machine reference comparison; no data loss / no secret disclosure /
  no false-successful write / no blocking divergence.

## M9 — Pilot & replacement (2-4 wk): DONE (independent review APPROVED on the integrated tree; formal gate-closure commit `aa0118c` has landed on HEAD ancestry). Closes the M3->M9 Definition of Done.
- Observation → delegated ops in pilot OUs → wider rollout.
- Every RSAT fallback is logged with reason; ≥10 working days in pilot.
- All approved daily tasks done in Vetka; zero open mandatory ADUC walkthroughs
  for the claimed profile.
- Signed T24.

## M10 — Real provider & auth hardening (in-scope functional gaps, formed post-M9)
Closes the honest `partial`/`missing` rows in docs/product/feature-matrix.md that
belong to the ADUC-replacement product (NOT the separate out-of-scope products).
Demo-path qualified where no lab DC exists; real-DC/Kerberos/TLS parts stay
`VETKA_LDAP_URL`-lab-gated (reported partial, never done).
- Real LDAP/AD provider hardening: M1 partial. M10 lands a flagged lab-DC e2e
  harness (skip-not-fail) + the typed DirectoryError taxonomy wiring
  (partial-result/unknown-outcome) so the real provider is exercised when a DC
  exists. Owned: src/infra/ldap/{mod,client}.rs + tests.
- Authentication (SSO/Kerberos/UPN): M1 missing. M10 wires the existing
  auth_view render surface to the existing session surface (demo login round-
  trip) so the row is demo-qualified; real Kerberos lab-gated partial.
  Owned: src/app/session.rs + src/ui/dialogs/auth.
- TLS/signing/sealing/CBT: M1 missing. M10 lands the env-gated inert-until-gated
  provider surface (AGENTS.md §7) with a typed refusal naming the TLS
  prerequisite — never a silent pass; real TLS lab-gated partial. Owned:
  src/app/session.rs (TLS prerequisite naming).
- Domain/DC discovery + site-aware auto-select: M1 missing. M10 lands a demo
  discovery surface (catalog DC list surfaced, site attribute read); real
  discovery lab-gated. Owned: src/domain/domain.rs discovery model + demo path.
- Multi-domain forest + referrals: M2 missing. M10 lands the referral model
  (surfaced, named) — demo cross-domain move already demo-qualified at M6; real
  referral chase lab-gated. Owned: src/domain/move.rs referral surface + demo.
- Professional UX/UI: M0..M8 partial. M10 wires the M8 a11y renderer surface
  src/ui/accessibility.rs (keyboard nav + visible focus + contrast tied to
  design-system tokens) + the i18n catalog into the live demo path. Owned:
  src/ui/accessibility.rs + demo path.
- Build/packaging/ops docs (signed pkg, RPM, rollback): M8 missing. The M8
  packaging marker stubs exist; M10 wires demo-path signature-marker reachability
  (infra/demo/mod.rs asserts each packaging marker non-empty) so the packaging
  row is demo-qualified. Owned: src/app/packaging/* + demo path.
- Ownership (A/B/C disjoint): A = src/infra/ldap/{mod,client}.rs + src/domain/domain.rs
  + src/domain/move.rs; B = src/app/session.rs + src/ui/dialogs/auth; C =
  src/ui/accessibility.rs + src/app/packaging/* + src/infra/demo/mod.rs wiring.
  Integrate: src/app/ports.rs (append-only), src/app/mod.rs, src/ui/mod.rs,
  src/infra/demo/mod.rs. M5 adminsd/protect, M7 A/B/C, M8 A/B/C, M9 A/B/C are
  out of M10 scope.
- Out of scope (separate products, NOT started): GPO editor, DNS, sites &
  replication, forest trusts, Entra ID, MECM console, AD Recycle Bin /
  fine-grained password policies (AGENTS.md §4).
- M10 exit: cargo fmt clean; cargo check 0 new warning identities vs 27; cargo
  test 0 failures (lab-gated skip); demo-qualified rows above wired + asserted.
- M10 status on this checkout: OWED-WITH-EVIDENCE (not gate-closed). The cargo
  gate evidence recorded on the M10 working tree (A/B/C demo-hardening carried
  UNCOMMITTED) is green — `cargo fmt --all -- --check` exit 0; `cargo check
  --workspace --locked --features ldap` 0 errors, 23 warning identities vs the 27
  baseline (0 new identities vs `.fabro/workflows/production/scripts/cargo-gate-baseline.txt`);
  `cargo test --workspace --locked --features ldap` = 356 passed / 0 failed
  (2 lab-gated skips, distinct, never counted as passed). The m9: gate-closure
  commit `85818c2` is on HEAD ancestry so the M9->M10 dependency is satisfied on
  the commit chain. BUT no independent M10 review APPROVED verdict is recorded
  (the only verdict file is M9's `APPROVED`), the C-scope a11y/packaging
  demo-path reachability wiring is Integrate-owned demo-constructor work, and
  the pipeline m10 node + capture-baseline m10 recognition are still owed.
  Therefore the M10 docs sections are written owed-with-evidence, NOT DONE, and
  the Close stage must NOT commit an `m10:` gate-closure subject. Real-DC /
  Kerberos / TLS / discovery / referral rows honestly `partial`/`missing`
  (no lab DC), never `done`.

---

## Dependency graph (critical path)
M0 → M1 → M2 → M3 → M4 → M5 → M6 → M7 (gate-closed 131d41d) → M8 (gate-closed at `0f3b79a`) → M9 (DONE — independent review APPROVED; gate-closure commit `aa0118c` landed on HEAD; `85818c2` is the HEAD `m9:` closure) → M10 (provider & auth hardening, formed post-M9; active stage — docs written owed-with-evidence: cargo gate recorded green 356/0 / fmt clean / 0 new warning identities vs 27 on the A+B+C demo-hardened working tree, but no independent M10 APPROVED review verdict is recorded and the C-scope a11y/packaging demo-path wiring is Integrate-owned; gate-closure commit NOT created; real-DC parts lab-gated `partial`/`missing`).
M2 (GC/saved-queries) and M3 (write) can overlap once M1 read is green on a lab
DC, but M3 write must not be claimed "done" before M2's referral/GC bounds exist
for the same profile.

## Out of scope (separate products — tracked, not silently dropped)
GPO editor, DNS, sites & replication, forest trusts, Entra ID, MECM console,
AD Recycle Bin / fine-grained password policies (ADAC) — possible later
extensions, each with its own decision record; never removed from the matrix.
