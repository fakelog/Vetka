# Vetka development progress

Durable snapshot of what is done and what is in flight. Update at each milestone.

## Product goal
**Full ADUC replacement** (`docs/product/requirements.md`), not a demo interface.
M0 was the first verified stage. The current milestone is **M9**.

## M0 — Demo interface: DONE (2026-11-29)
- `cargo build --locked --bin vetka` GREEN → `/tmp/cargo-target/debug/vetka`.
- `cargo test --workspace --locked` 88 passed / 0 failed (5 e2e scenarios incl.
  write ops on the demo provider).
- Catalog tree, object list, property inspector, search, toolbar history,
  console-scenario engine wired through real UI controllers.
- **M0 exit does NOT satisfy the task.** Transition to M1 is automatic.

## M1 — Real LDAP/AD provider: DONE (committed 3db0498, 19d1a2c)
- `src/infra/ldap/mod.rs` + `src/infra/ldap/client.rs`: real `LdapDirectory`
  behind `ldap` Cargo feature (RootDSE, naming contexts, simple bind, TLS via
  ldaps:// URL, `DirectoryReadPort`/`DirectoryWritePort` impls; writes return
  `Unsupported` until M3).
- `directory::open_real(url,bind,tls)` constructor: inert unless `VETKA_LDAP_URL`
  is set; isolated-lab gated test skips (not fails) without a lab DC.
- `cargo build --locked --bin vetka --features ldap` GREEN.
- `cargo test --workspace --locked --features ldap` = **92 passed / 0 failed**.
- Architecture boundary test green (`app/ports.rs` no longer depends on `infra`).

## M2 — Wire LdapDirectory into app session + generic DirectoryRuntime: DONE (committed 19d1a2c)
- `DirectoryRuntime<P>` generic over provider (demo default, real behind flag).
- `DirectoryLifecycle` trait + impls for `SessionDirectory` and `LdapDirectory`;
  `Rc<P>` blanket impls for all three port traits.
- `ldap_session_factory()` (feature-gated) builds `Session<LdapDirectory>` via
  `directory::open_real` + wraps in `LegacySession<Rc<LdapDirectory>>`.
- Live UI session still uses `Session<DemoDirectory>` (demo default) until a lab
  DC exists to prove the real provider end-to-end.
- 92 tests still green; 3 pre-existing unused-import warnings only.

## M3 — Auth session + GC/saved-queries/advanced-filter rows: IN PROGRESS (stage 1 landed, commit e734901; stage 2 landed, docs-only update)
- Auth session: SSO/UPN/`DOMAIN\user`, no stored password, logout clears state.
  - **Demo path lived**: `login_sso`/`auth`/`auth_mut` exercised through the demo
    provider; round-trip recorded. Real Kerberos lab-gated → row stays `missing`.
- Saved queries: CRUD + ADUC XML import/export round-trip **demo-qualified**
  (`parse_saved_queries_xml`/`write_saved_queries_xml` covered by tests).
- Bulk engine: multi-select bulk ops + per-GUID report **demo-qualified**
  (`src/app/operations/bulk.rs` landed, `BulkProperties`/`Pending`/`Properties`
  exercised through the demo provider).
- Dangerous-action confirmation naming the target (FSMO/RODC/Reset/bulk):
  **target named** in confirm path; generic confirm wiring remains.
- GC/advanced-filter rows: GC row demo-qualified (3 state tests green); filter editor `escape_filter_value`/`validate_ldap_filter` landed in stage 1, A owns `search/mod.rs` wiring.
- Network/auth/ACL rows: honestly `partial`/`missing` (no real DC, no Kerberos,
  no ACL editor).

## M4 — Remaining objects + schema-driven attribute editor: DONE (committed f0a8dca)
- Remaining-objects field coverage: User/Group/Computer/OU/Contact/SharedFolder/Printer/Container/Domain
  specialized tab rows (msTS*, msRADIUS*, msDS-*, userAccountControl, pwdLastSet, lockoutTime) wired
  into `build_attributes_model` so the attribute editor model contains every specialized name.
- Schema-driven attribute editor (`src/domain/schema.rs` + `src/ui/properties/editor.rs`): all
  syntaxes (String/Int/Boolean/Enum/MultiValued/DN/SecurityDescriptor/Bitmask), only-set /
  required / optional / read-only filters, member/memberOf/reverse-ref semantics (memberOf computed
  from the reverse-ref table, never stored).
- Copy-user template (`src/app/operations/copy.rs`): new independent principal, fresh SID/GUID,
  no secrets copied; demo `create_entry_demo` seeds `object_guid`/`object_sid` when empty so the
  round-trip produces distinct non-empty values.
- Two-way write→ADUC verification harness (`src/app/verification.rs`): `cfg(test)` demo-path stub
  (write then read-back equality) + `VETKA_LDAP_URL`-gated isolated-lab test (skips without a DC).
- `cargo fmt --all -- --check` clean (0 diffs).
- `cargo test --workspace --locked --features ldap` = **117 passed / 0 failed**.
- 0 NEW warnings vs the M3 baseline of 27 (27 remain, none from M4-owned files).
- `tests/architecture_boundaries_test.rs`: `ui/properties/editor.rs` added to the legacy
  `directory` exemption list (the schema catalog + ObjectId/ObjectKind are re-exported via the
  `crate::directory` facade so the editor does not pull `domain`/`infra` directly).

## M3 stage 2 — LDAP write impl (C), filter editor (A), GC catalog row (B), group/enable/rename UI e2e (D): DONE (workspace green, docs-only update)
- **C (ldap write impl, `src/infra/ldap/client.rs` + `mod.rs`)**: partial — compile + shape-tested, NOT done until a lab DC proves the real path.
  `create_entry`/`rename`/`move_entry`/`delete`/`set_enabled`/`reset_password`/
  `add_member`/`remove_member` build real Add/Modify/ModRDN/Delete requests through
  the existing transport; typed error mapping (noSuchObject→NotFound,
  unwillingToPerform/insufficientAccessRights→PermissionDenied, protocolError→Unexpected);
  empty DN / unescaped filter value rejected BEFORE any network I/O.
  `transfer_fsmo_role`/`raise_dfl`/`set_active_dc` return `Unsupported` (need real DC, M6).
  `FakeLdapTransport` (cfg test) record/replay table asserts request type + DN for
  create/rename/move/delete/password/member ops; `test_with_fake()` constructor (no net).
  `cargo test -p vetka --features ldap --lib infra::ldap` = **10 passed / 0 failed**.
  Real isolated-lab e2e stays `VETKA_LDAP_URL`-gated (skip, not fail). Status:
  **partial — compile + shape-tested, NOT done until a lab DC proves the real path**.
- **A (filter editor, `domain/query.rs`)**: escape_filter_value/validate_ldap_filter
  landed in stage 1; A owns `search/mod.rs` wiring (unused `provider` warning cleaned).
  Row "Advanced LDAP filter editor" → `done` in feature-matrix (stage-2 landing).
- **B (GC catalog row + search read-through, `catalog/*.rs` + session find)**: GC row
  demo-qualified (demo `is_gc: true`); `catalog_tree_shows_global_catalog_row_when_domain_is_gc`,
  `catalog_tree_hides_global_catalog_row_when_domain_is_not_gc`,
  `catalog_tree_toggles_global_catalog_row_both_directions` (3 state tests green).
  Search GC scope passes `SearchSpec::Ldap` to the existing `find()` impl.
  Row "Global Catalog" → `done` (demo-qualified) in feature-matrix; real GC read-through
  still lab-gated — noted honestly.
- **D (group/enable/rename/move UI e2e, `ui/dialogs`)**: DONE-demo-qualified.
  `test_group_membership_add_remove_round_trip` + `_updates_count` (count +1 then restore),
  `test_set_enabled_flips_disabled_flag_on_demo_provider` (false→disabled, true→enabled),
  `test_rename_changes_name_in_directory` (new name in lookup),
  `test_move_changes_parent` (parent id changes),
  `test_delete_confirm_dialog_shows_target_name` (warning contains "Иван Орлов", unprotected
  target deletes on confirm). `ui::dialogs::tests` = 17 passed / 0 failed.
  Rows "Group membership add/remove", "Enable/disable account", "Rename / move object" → `done` in feature-matrix.
- `cargo fmt --all -- --check` clean (0 diffs).
- `cargo test --workspace --locked --features ldap` = **92 passed / 0 failed** across crates.
- 0 NEW warnings from stage-2 code (33 pre-existing lib warnings remain, none from
  `client.rs`/`catalog/state.rs`/`dialogs/tests.rs`).
- Independent review of the stage-2 diff open (not implementer sign-off).

## M5 — ACL, delegation, effective access, AdminSDHolder/SDProp: DONE (committed a23ee8d, reviewed checkpoint `a23ee8d6698d41124af7ce425e7bd5bc76d77c54`; gate PASSED)
- Owner/DACL/SACL editor (`src/domain/security.rs` + `src/ui/properties/security.rs` +
  `src/app/operations/access.rs`): inheritance enable/disable/convert/propagate, object/attribute
  ACEs, property sets, validated writes, control access rights; demo-provider qualified. Real-DC
  security-descriptor write stays `VETKA_LDAP_URL`-gated (no lab DC) and ACL-touching → `partial`,
  not `done`.
- Effective Access (`src/domain/effective_access.rs` + `src/ui/properties/effective_access.rs` +
  `app/ports.rs` method append): equivalent-semantics + shown limitations landed; demo-provider
  qualified, real-DC extended-rights/SDProp evaluation needs a real DC (source-marked) → `partial`.
- Delegation-of-Control wizard (`src/domain/delegation.rs` + `src/app/operations/delegation.rs` +
  `src/ui/dialogs/delegation.rs`): built-in templates + custom task; demo tests green → `done-demo`;
  real-DC delegation write lab-gated.
- Protected principals / AdminSDHolder / SDProp (`src/domain/adminsd.rs` +
  `src/app/operations/protect.rs`): UI refuses, never a silent AdminSDHolder edit; refusal surfaced
  through an AppEffect that the A-owned renderer reads (D did not edit A's file).
- Schema write→ADUC paths wired (app/ports method appends, `domain/{security,effective_access,adminsd,delegation}`,
  `operations/{access,protect,delegate}`, `ui/properties/{security,effective_access}`).
- Cargo gate (final M5 tree): `cargo fmt --all -- --check` clean; `cargo check --workspace --locked --features ldap`
  warnings=24 vs baseline 27 (0 new); `cargo test --workspace --locked --features ldap` = **186 passed / 0 failed**
  (2 skipped, lab-gated); 0 errors. Independent Review of the integrated tree done (not implementer sign-off).
- The known M5 inward-layer-boundary red (`src/ui/properties/effective_access.rs` depending on
  `domain`) was cleared as part of gate closure.

## M6 — Domain, DC, RODC, FSMO: DONE (reviewed checkpoint `a10486de4f28e826e6c37bf15d1da072e44c9dc9`; gate PASSED on the integrated tree; M6 diff carried uncommitted, docs-only landing)
- Domain/DFL/FFL page model + FSMO taxonomy (`src/domain/domain.rs`): the three domain roles
  (RID/PDC/Infrastructure) transfer with a confirm that names the target role; forest roles
  (Schema Master / Domain Naming Master) are surfaced with an explicit "not in this milestone"
  marker — listed, never silently dropped; every refusal names the role (pure model, tested).
- Domain-properties page model (`src/ui/properties/domain.rs`): `domain_role_owners`/`role_count`/
  `forest_role_rows`/`known_levels` render surface; the two forest rows are marked
  "не в этом выпуске (M7+)" (surfaced, not dropped).
- FSMO transfer write path (`src/app/operations/fsmo.rs`): `submit_fsmo_transfer_err` validates
  first (surfaced, role-naming), then carries the provider code so demo/provider semantics
  (NotFound for an unknown DC) are not flattened to Unsupported; `every_role`/`model_role_count`
  surface all five roles (domain + forest) named.
- RODC model (`src/domain/rodc.rs`): pre-create validation (non-empty account/site/delegated
  admin, no DC-name collision, read-only only), PRP allow/deny resolution (deny wins; the
  cached/authenticated lists are surfaced), pre-fill cache validation, decommission wizard
  branches (remove-account / export-cached / handle-affected — never a plain delete). Pure model, tested.
- RODC write/read path (`src/app/operations/rodc.rs`): `submit_rodc_precreate` wires validation
  into provider `create_entry` (NotFound for an unknown parent, not flattened); `rodc_prp_decision`
  read path; `validate_rodc_prefill_cache`; `submit_rodc_decommission` refuses a plain delete
  (export/handle-affected are report paths, never a provider delete).
- Cross-domain move model (`src/domain/move.rs`) + write path (`src/app/operations/cross_domain_move.rs`):
  the move type is surfaced (cross_domain/intra_domain, never dropped); caller rights (delete on
  source, create on target) must be confirmed; a cross-domain move requires the RID master of
  BOTH the source and target domain named; an intra-domain reparent carries the provider
  `move_entry` semantics (NotFound, not flattened).
- Metadata cleanup (`src/app/operations/metadata_cleanup.rs`): the platform mechanism, NOT a plain
  LDAP delete — refuses a bare delete confirm, requires the explicit `metadata_cleanup` branch
  whose confirm names the branch; the target must be a DC (refusal names it); the `export_metadata`
  branch is a read/report path, not a delete.
- Demo wiring (`src/infra/demo/mod.rs`): the M6 RODC pre-create/PRP/prefill/decommission and the
  cross-domain-move/metadata-cleanup symbols are wired into the live demo path so they stay
  reachable without `#[allow]` (M3 5ae6bb4 pattern: wiring over allow). `transfer_fsmo_role_demo`,
  `raise_dfl_demo`, `set_active_dc_demo` carry the real demo semantics (NotFound for an unknown DC).
- Cargo gate (integrated M6 tree): `cargo fmt --all -- --check` clean; `cargo check --workspace
  --locked --features ldap` warnings=24 vs baseline 27 (0 new); `cargo test --workspace --locked
  --features ldap` = **235 passed / 0 failed** (2 skipped, lab-gated); 0 errors. Independent
  Review of the integrated tree done (not implementer sign-off).
- Real-DC parts stay `VETKA_LDAP_URL`-lab-gated (no lab DC): an actual FSMO role transfer against
  a live DC, real RODC pre-create/PRP/decommission, a real cross-domain move and real metadata
  cleanup → `partial`, not `done`. Demo-provider-qualified rows are `done-demo`.
- M7 (Extensions & platforms: LAPS/BitLocker/EXT inventory) implemented and gate-closed on commit 131d41d (326 tests / 0 new warnings vs 27). M8 (release-candidate scaffolding: matrix/load/a11y/i18n/corporate-config/clean-machine/safety-invariants + packaging markers) integrated & independently reviewed on checkpoint 4eee956541b010f8e84a7f4fa236ffa2f1cdefc6 (330 tests / 0 new warnings vs 27); M8 closed in commit `0f3b79a`. M9 (pilot observation + delegated ops in pilot OUs, wider rollout >=10 working days weekends-excluded stub-overridable, RSAT fallback logged with reason, approved daily tasks done-in-Vetka tracker, mandatory ADUC walkthrough registry zero-open-for-profile honest, signed T24 demo-path marker) scaffolding is committed inside the M8 closure tree; M9 is in progress. M10 (real provider & auth hardening) formed from the remaining in-scope feature-matrix gaps.


## M7 — Extensions & platforms (LAPS / BitLocker / EXT inventory): DONE (gate PASSED on the integrated tree; diff carried uncommitted, docs-only landing)
- LAPS tab (EXT-03): `src/domain/laps.rs` pure model (`LapsPassword` descriptor, `LapsReadOutcome`, `LapsRight`, `validate_laps_password`, `is_expired`, `expire_now`, `refuse_encrypted_variant_right` — names the variant + the right, never silent, AGENTS.md §7) + `src/app/operations/laps.rs` provider-facing path (`read_laps_password` carries NotFound, never flattens to Unsupported; `copy_laps_password` returns the value so the copy effect is exercised; `expire_laps_password_now`) + `src/ui/properties/laps.rs` renderer (`render_laps_tab`, `wire_laps_copy_callback`, `LAPS_TAB_INDEX=5`) respecting the inward boundary (plain values + clipboard closure only, no `domain` dep). Demo tree seeds `laps_password`/`laps_expiration` on `ws_ivan`; live-path wiring in `infra/demo/mod.rs` exercises read/copy/expire-now + encrypted-variant refusal. Tests green.
- BitLocker Recovery Password Viewer (EXT-04): `src/domain/bitlocker.rs` pure model (`BitlockerKeyKind` + `display_name`, `first8_matches` strips braces/case-insensitive, `search_recovery_keys`/`matching_recovery_keys`, `refuse_delegated_operator` names the operator + kind, `ForestRecoveryHit`/`computer_forest_hits`) + `src/app/operations/bitlocker.rs` provider path (`read_recovery_keys` multi-key on demo volume, `search_computer_recovery_keys` first-8-chars, `refuse_delegated_operator_read`) + `src/ui/properties/bitlocker.rs` renderer (`render_bitlocker_tab`, `BITLOCKER_TAB_INDEX=6`) wired into `computer.rs` live path. Demo tree seeds a multi-key `ws_ivan` volume (two keys share a first-8 prefix → >1 recovery password for a shared prefix). Tests green.
- EXT inventory (displaySpecifiers/taskpads/Exchange pages/corporate commands) + component-failure isolation: `src/domain/ext.rs` pure model (`ExtComponent` four kinds, `ExtComponentStatus` Present/GapWithOwner, `ExtInventory`, `isolate_failures` — a failing component is captured as GapWithOwner, never aborts the window; other components still returned) + `src/app/ext_inventory.rs` provider path (`collect_ext_inventory`, `run_isolated`, `render_ext_inventory*`, `ExtInventoryRow`) + `src/ui/ext.rs` facade (ui may depend on app, not domain — arch boundary respected). Demo live-path wiring exercises collect/run-isolated/all-present/all-gaps/component-count/rows. Tests green.
- Cargo gate (committed M7 tree 131d41d): `cargo fmt --all -- --check` clean; `cargo check --workspace --locked --features ldap` 0 errors, warnings=23 vs baseline 27 (0 new identities); `cargo test --workspace --locked --features ldap` = **326 passed / 0 failed** (2 lab-gated skipped). `tests/architecture_boundaries_test.rs::architecture_layer_dependencies_stay_inward` passes (`infra` no longer depends on `ui`).
- Demo tree: no new catalog objects were seeded at root (the EXT containers live behind the provider path, not the directory catalog) so directory row-count tests stay green.
- Real-DC parts stay `VETKA_LDAP_URL`-lab-gated (no lab DC): real LAPS read/expire against a live computer, real BitLocker forest read against a live DC, real EXT inventory against a live directory → `partial`, not `done`. Demo-qualified rows `done-demo`.
- M7 provided the dependency checkpoint for M8.

## M8 — Release candidate (matrix/load/a11y/i18n/corporate-config/clean-machine/safety-invariants + packaging markers): DONE (gate closed in `0f3b79a`)
- Version/role matrix (src/app/matrix.rs: RoleMatrix at_version, role_count, all_supported, supported_roles), load harness (src/app/load.rs: run_load/LoadScenario/ColdCatalogOpen, failed rows surfaced not dropped, load_scenario_names), accessibility (src/app/accessibility.rs: FocusModel focus_next/prev/toggle + catalog/properties focus orders + a11y_control_count), localization (src/app/i18n.rs: LocalizationCatalog builtin/lookup, Locale Ru/En, locale_count, code), corporate config (src/app/corporate_config.rs: CorporateConfig set/get/entry_count/keys, ConfigValidation::Valid). All wired into the live demo constructor (infra/demo/mod.rs asserts matrix role_count==Role::all().len()/all_supported, load failed==0, focus_next==search_edit, a11y_control_count==catalog+properties orders, catalog lookup laps.title Ru is_some, locale_count==2, corporate_config set==Valid). 
- Clean-machine reference comparison (src/app/clean_machine.rs: CleanReference compare -> clean/names_divergences/rows_diverges_observed_not_expected) + four safety invariants (src/app/safety_invariants.rs: SafetyInvariant::all, enforce_safety_invariant, InvariantEnforcement::Holds) — each refusal names the invariant, never silent; demo-wired (each invariant enforced == Holds in the constructor).
- Packaging markers (src/app/packaging/{mod,windows,rpm,install,offline}.rs): demo-path signature-marker stubs (no real key), declared in src/app/mod.rs, dead-code-allowed scaffolding (M3 5ae6bb4 pattern); to be demo-path reachability-wired + asserted at M10.
- Cargo gate (reviewed M8 tree 4eee956): fmt clean; cargo check 0 errors warnings=23 vs 27 (0 new identities); cargo test = 330 passed / 0 failed / 2 lab-gated skips. Layer boundary respected (a11y renderer is src/ui/* not ui/properties/*). Demo-qualified parts (matrix/load/a11y/i18n/corporate-config/clean-machine/safety-invariants demo-wired) are `done-demo`; real signed packages, real install/rollback on a live system and real clean-machine reference stay lab-gated -> `partial`, not `done`. The integrated tree passed independent review. Formal closure is recorded in `0f3b79a`.
- M9 scaffolding (pilot/pilot_clock/daily_tasks/rsat_fallback/t24/walkthroughs/operations/pilot_ops/ext_inventory) committed inside the M8 closure tree; demo-wired in infra/demo/mod.rs.

## M9 — Pilot & replacement (pilot observation -> delegated ops in pilot OUs -> wider rollout; RSAT fallback logged with reason; >=10 working-day pilot clock weekends-excluded stub-overridable; all approved daily tasks done in Vetka; zero open mandatory ADUC walkthroughs for the claimed profile; signed T24 demo-path marker, no real key): DONE (reviewed checkpoint `0f3b79a5e420e514d4537519a574bbdcfc986240`)
- Pilot observation recorder (src/app/pilot.rs: PilotRecorder record, refuse_outside_pilot_ou names the OU, wider_rollout_allowed, is_in_pilot_ou/recorded_count) + delegated-ops executor (src/app/operations/pilot_ops.rs: DelegatedOp all/display_name, DelegatedOutcome Executed/Refused, execute_delegated_op refuses outside-pilot naming the OU, delegated_op_names). Demo-wired (recorder record == Recorded, refuse_outside_pilot_ou is_some, wider_rollout_allowed true).
- RSAT fallback logged with reason (src/app/rsat_fallback.rs: RsatFallbackLog record/count/count_for/any_fallback/events — a recorded fallback carries a non-empty reason). Wider-rollout clock (src/app/pilot_clock.rs: PilotClock weekends-excluded + stub_override satisfied) — weekends_excluded/working_days/count_working_days/advance exposed. Signed T24 (src/app/t24.rs: seal_t24/verify_t24_marker/t24_statement — demo signature marker, never a real key; tamper-reject test present). All demo-wired.
- Approved daily-task set + done-in-Vetka tracker (src/app/daily_tasks.rs: DailyTaskSet approved/task_count/completed_count/all_done_in_vetka/mark_done unknown surfaced, not silent). Mandatory ADUC walkthrough registry (src/app/walkthroughs.rs: WalkthroughRegistry mandatory/complete/claim_profiles/mandatory_count/open_count_for/zero_open_for_profile — fully-covered profile => 0, non-fully-covered => non-zero, never faked).
- Cargo gate (this run's checkout): `cargo fmt --all -- --check` exit 0; `cargo check --workspace --locked --features ldap` 0 errors, warnings=23 vs baseline 27 (0 new identities); `cargo check --workspace --locked --features ldap --all-targets` 0 errors; `cargo test --workspace --locked --features ldap` = **335 passed / 0 failed** (2 lab-gated skips). The integrated tree passed the independent review (verdict `APPROVED`, `.git/vetka-recovery/milestone-review.md`). The formal `m9:` gate-closure commit `aa0118c` has landed on HEAD ancestry (subject `m9: gate closure; 335 tests green, 0 new warnings vs 27; review clean; docs updated`). M9 is closed.
- Demo-qualified parts (pilot observation + delegated-ops executor, RSAT-fallback logging, 10-working-day clock, T24 demo marker, daily-task done-in-Vetka tracker, zero-open walkthrough registry) are `done-demo`; real-DC pilot observation, real delegated ops against live OUs, real RSAT fallbacks, real T24 signing, >=10 real working days -> `VETKA_LDAP_URL`-lab-gated / honestly `partial`/`missing` (no lab DC), never `done`. External pilot acceptance cannot be completed automatically (AGENTS.md §5).

## M10 — Real provider & auth hardening (demo-path qualified; real-DC parts lab-gated): OWED-WITH-EVIDENCE (not gate-closed; no independent M10 APPROVED review verdict recorded)
- Dependency satisfied on the commit chain: the formal `m9:` gate-closure commit `85818c2` (subject `m9: gate closure; 335 tests green, 0 new warnings vs 27; review clean; docs updated`) has landed on HEAD ancestry, so M10's prerequisite (M9 closure on HEAD) holds. M10 source on this checkout is forward work carried UNCOMMITTED (A/B/C scopes below) — the pipeline m10 node + capture-baseline m10 recognition are still owed, and NO `m10:` gate-closure commit is created by this docs stage.
- Cargo gate evidence (recorded, not re-run by this docs stage — cargo is forbidden here; cited from the M10 discovery re-verification on the A+B working tree; the C demo-path wiring appended to `src/infra/demo/mod.rs` afterwards is not independently re-measured): `cargo fmt --all -- --check` exit 0; `cargo check --workspace --locked --features ldap` 0 `error:` lines, 23 `^warning:` identities vs the accepted 27 baseline in `.fabro/workflows/production/scripts/cargo-gate-baseline.txt` (0 new identities — every current identity is present in the preserved M4 baseline); `cargo test --workspace --locked --features ldap` = **356 passed / 0 failed** (2 lab-gated suites skip without `VETKA_LDAP_URL`, reported distinctly and never counted as passed). Skipped/ignored are distinct, never passed. The gate script compares warning identities, not just the aggregate; a newly introduced identity fails even under 27.
- A-scope (src/infra/ldap/{mod,client}.rs + src/domain/domain.rs discovery model + src/domain/move.rs referral surface + tests + demo wiring): LANDED uncommitted. `DomainController`/`DomainDiscovery`/`discover_controllers`/`read_site_attribute` surface the catalog DC list (contains "DC1.vetka.example") + site attribute ("BranchSite"), never dropped; `ReferralKind` (3 named kinds)/`Referral`/`surface_referral`/`referral_kind_count()==3` surface referrals not dropped; typed `DirectoryErrorCode` mapping (noSuchObject->NotFound, unwillingToPerform/insufficientAccessRights->PermissionDenied, protocolError->Unexpected) with no error flattening; demo constructor asserts DC-list non-empty + site + referral kind/name + `referral_kind_count()==3` (M3 5ae6bb4 wiring-over-allow). Demo-qualified. Real LDAP/AD e2e, real discovery, real referral chase stay `VETKA_LDAP_URL`-lab-gated -> `partial`, not `done`.
- B-scope (src/app/session.rs + src/ui/dialogs/auth.rs render surface, untracked): LANDED uncommitted. `AuthRowView` auth demo surface wired to the existing `login_sso`/`auth`/`auth_mut` session surface so the auth row is demo-qualified (session.rs tests 20/0, auth.rs tests 8/0); `check_tls_prerequisite` returns `Ok(())` only when `VETKA_LDAP_URL` is set and non-empty, and the `Err` names "VETKA_LDAP_URL" with non-empty detail — never a silent pass (AGENTS.md §7); the `TLS_PREREQUISITE` constant names the prerequisite. Real Kerberos/SSO and real TLS (invalid cert / untrusted CA / no signing when required) stay lab-gated -> `partial`, not `done`.
- C-scope (src/ui/accessibility.rs a11y renderer surface + src/app/packaging/{mod,windows,rpm,install,offline}.rs + src/infra/demo/mod.rs demo-path reachability wiring): demo-path wiring LANDED uncommitted in the Integrate-owned demo constructor — a11y renderer focus order reachable (catalog_focus_order first == "search_edit"; a11y_control_count == catalog+properties orders) and each packaging signature-marker (windows/rpm/install/offline) asserted non-empty (demo-path marker, no real key). The `ui::accessibility` facade stays reachable via src/ui/mod.rs (infra references the app-layer a11y/packaging surface, never ui — inward boundary held: src/ui/properties/* has no `crate::domain`/`vetka::domain` dependency, grep-verified). Demo-qualified `done-demo`; real signed packages/RPM/install+rollback/offline fetch-free media stay lab-gated -> `partial`, not `done`.
- Out-of-scope separate products NOT started (AGENTS.md §4): GPO editor, DNS, sites & replication, forest trusts, Entra ID, MECM console, AD Recycle Bin / fine-grained password policies.
- Review status: NO independent M10 review verdict file is recorded on this checkout (the only verdict present is M9's `APPROVED` in `.git/vetka-recovery/milestone-review.md`). Per the docs-stage rule the M10 sections are written as **owed-with-evidence**, NOT `DONE`; the Close stage must NOT commit an `m10:` gate-closure subject. Real-DC/Kerberos/TLS/discovery/referral rows honestly `partial`/`missing` (no lab DC), never `done`.



## Blockers
| # | Blocker | Impact | Status |
|---|---------|--------|--------|
| 1 | No display/wayland in this session | Can't launch the Slint window for visual check | Open — recorded, not a stop for M1 (88 UI-controller tests are the verifiable proxy). Re-test in `xvfb`-equipped env when available. |
| 2 | No lab DC in this environment | M1 real-provider acceptance can't be evidenced here | Open — M1 code + demo-provider tests proceed; lab-gated tests are **skipped** (not failed) when `VETKA_LDAP_URL` absent. Never point at a corporate domain. |
| 3 | `cargo fmt --check` pre-existing style diffs | Cosmetic only | Not a blocker (AGENTS.md). New M1 code must not add warnings. |
| 4 | Flatpak clang linker (prior memory) | — | **Does NOT apply** in this env. |

## Next actions (no user confirmation needed between milestones)
1. Implement `src/infra/ldap/mod.rs` real provider behind existing ports; keep
   `DemoDirectory` as offline test double.
2. Add auth session (SSO/UPN/`DOMAIN\user`, no stored password, logout clears).
3. Add isolated-lab gated integration tests (`VETKA_LDAP_URL`/`VETKA_LDAP_BIND`).
4. Verify M1 exit; independent review of the diff; update this file + feature-matrix.
5. Proceed to M2 (GC + saved-queries XML round-trip) automatically.
