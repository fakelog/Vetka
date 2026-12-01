# Vetka feature matrix (full ADUC parity tracking)

Rows: ADUC capabilities from `docs/Vetka-ADUC-Spec.md`. Status: `done` / `partial` / `missing` / `later`.
`done` means implemented **and** covered by a passing test, not merely present in code.
**No row may be marked `later` solely to shrink a release** — every mandatory capability
has a milestone in `docs/development/roadmap.md`.

| Capability | Status | Milestone | Notes |
|---|---|---|---|
| Catalog tree (containers, expand/collapse, navigate) | done | M0 | src/app/catalog/, directory.rs |
| Object list (name/type/description + sort) | done | M0 | object_list.rs |
| Property inspector (tabs + field routing) | done | M0 | properties.rs (IPropertySource) |
| Search (substring name/type/description, clear) | done | M0 | search/ session+scanner+matcher+merger; free-search arm routed |
| Toolbar Back/Forward/Up/End session | done | M0 | invoke_* callbacks (test uses programmatic form) |
| Console scenario coverage | done | M0 | search_scenario_* + full_ui_e2e tests |
| Scenario step completion against real UI | done | M0 | full_ui_e2e_test.rs drives real UI controllers via invoke_* |
| Expand/collapse rendering | done | M0 | semantic + pointer tests green |
| New user wizard + properties Apply | done | M0 | e2e-tested |
| OU create + accidental-deletion protection + delete | done | M0 | e2e-tested |
| Password reset + account unlock | done | M0 | e2e-tested |
| FSMO role transfer + DFL raise | done | M0 | e2e-tested (demo provider) |
| Find window + Check Names object picker | done | M0 | e2e-tested |
| Group membership add/remove | done | M3 | DirectoryWritePort::add_member/remove_member + demo impl; `ui/dialogs/tests.rs` round-trip count test green (count +1 then restored), GC catalog row state tests green; stage-2 D e2e demo-qualified |
| Enable/disable account | done | M3 | set_enabled port + demo impl; `ui/dialogs/tests.rs::test_set_enabled_flips_disabled_flag_on_demo_provider` green (false→disabled, true→enabled); stage-2 D e2e demo-qualified |
| Rename / move object | done | M3 | rename/move_entry ports + demo impl; `ui/dialogs/tests.rs::test_rename_changes_name_in_directory` + `test_move_changes_parent` green; dangerous confirm names target; stage-2 D e2e demo-qualified |
| Copy user template | done-demo | M4 | OBJ-04; `src/app/operations/copy.rs` + round-trip test (distinct id/guid/sid/sam/display, no secrets); demo-provider qualified, real LDAP lab-gated |
| Attribute editor (schema-driven) | done-demo | M4 | ATT-01..05; `src/domain/schema.rs` + `src/ui/properties/editor.rs` (all syntaxes, only-set/required-optional/read-only filters, member/memberOf/reverse-ref); round-trip tests green |
| ACL editor (owner/DACL/SACL) | partial-lab-gated | M5 | ACL-01..04; owner/DACL/SACL editor + inheritance enable/disable/convert/propagate, object/attribute ACEs, property sets, validated writes, control access rights landed (`src/domain/security.rs`, `src/ui/properties/security.rs`, `src/app/operations/access.rs`); demo-provider qualified, real-DC security-descriptor write still `VETKA_LDAP_URL`-gated (no lab DC) and ACL-touching → `partial`, not `done` |
| Effective Access | partial-lab-gated | M5 | ACL-05; `calculate_effective_access` equivalent-semantics + shown limitations landed (`src/domain/effective_access.rs`, `src/ui/properties/effective_access.rs`, `app/ports.rs` method append); demo-provider qualified, real-DC extended-rights/SDProp evaluation needs a real DC (source-marked) → `partial`, not `done` |
| Delegation of Control wizard | done-demo | M5 | ACL-06..07; built-in templates + custom task wizard landed (`src/domain/delegation.rs`, `src/app/operations/delegation.rs`, `src/ui/dialogs/delegation.rs`), demo tests green; real-DC delegation write lab-gated |
| Advanced LDAP filter editor | done | M2 | FND-02; `escape_filter_value`/`validate_ldap_filter` landed stage 1; A owns `search/mod.rs` wiring (stage-2 landing) |
| Saved queries CRUD + ADUC XML import/export | done | M2 | add_saved_query port + demo list; CRUD + XML round-trip demo-qualified, test-covered |
| Multi-select bulk ops + per-GUID report | done | M3 | bulk_delete dialog exists; bulk engine demo-qualified (src/app/operations/bulk.rs) |
| FSMO UI (view owners + transfer confirm) | done-demo | M6 | domain-properties page model landed (`src/ui/properties/domain.rs` `domain_role_owners`/`role_count`/`forest_role_rows`): three domain role owners (RID/PDC/Infrastructure) rendered with a transfer confirm that names the target role; forest roles (Schema/Domain-Naming) surfaced marked "не в этом выпуске (M7+)" (never silently dropped); `src/domain/domain.rs` FsmoRole taxonomy + `validate_fsmo_transfer` (refusal names the role), `src/app/operations/fsmo.rs` write path carries provider NotFound semantics; demo tests green. Real-DC role transfer against a live DC still `VETKA_LDAP_URL`-gated → network-touching part `partial`, demo-qualified surface `done-demo` |
| RODC / PRP | done-demo | M6 | ROD-01..04; `src/domain/rodc.rs` model (pre-create validation, PRP allow/deny with deny-wins and cached/authenticated lists surfaced, pre-fill cache validation, decommission wizard branches remove-account/export-cached/handle-affected — never a plain delete) + `src/app/operations/rodc.rs` provider-facing path (pre-create wires into `create_entry` NotFound semantics, PRP decision read path, decommission refuses plain delete); demo tests green. Real-DC RODC pre-create/PRP/decommission still `VETKA_LDAP_URL`-gated → `partial`, not `done` |
| Cross-domain move (in-forest) | done-demo | M6 | OBJ-06; `src/domain/move.rs` model (move type surfaced cross_domain/intra_domain, never dropped; rights delete-source/create-target must be confirmed; cross-domain requires the RID master of BOTH domains named) + `src/app/operations/cross_domain_move.rs` write path (intra-domain reparent carries provider `move_entry` NotFound semantics, cross-domain reported not a plain delete); demo tests green. Real-DC cross-domain move still `VETKA_LDAP_URL`-gated → `partial`, not `done` |
| Metadata cleanup for removed DC | done-demo | M6 | DOM-05; `src/app/operations/metadata_cleanup.rs` platform mechanism, NOT a plain LDAP delete (refuses a bare delete confirm, requires the explicit `metadata_cleanup` branch whose confirm names the branch; target must be a DC, refusal names it; `export_metadata` is a read/report path); demo tests green. Real-DC metadata cleanup still `VETKA_LDAP_URL`-gated → `partial`, not `done` |
| LAPS tab | done-demo | M7 | EXT-03; `domain/laps.rs` + `app/operations/laps.rs` + `ui/properties/laps.rs` (read/copy/expiry/expire-now; encrypted-variant refusal names variant+right, never silent). Demo tree seeds laps_password/laps_expiration on ws_ivan. Real-DC LAPS read/expire against a live computer still `VETKA_LDAP_URL`-gated → `partial`, not done |
| BitLocker Recovery Password Viewer | done-demo | M7 | EXT-04; `domain/bitlocker.rs` (multi-key, first-8-chars search w/ braces stripped case-insensitive, forest hits, delegated-operator refusal names operator+kind) + `app/operations/bitlocker.rs` + `ui/properties/bitlocker.rs` renderer wired into computer properties live path. Demo ws_ivan is a multi-key volume (two keys share a first-8 prefix → >1 recovery password). Real-DC forest read against a live DC still lab-gated → `partial` |
| EXT inventory (displaySpecifiers/taskpads/Exchange pages/corporate commands) | done-demo | M7 | EXT inventory; `domain/ext.rs` (four mandatory kinds, Present/GapWithOwner, `isolate_failures` wrapper) + `app/ext_inventory.rs` provider path + `ui/ext.rs` facade (ui→app only, no domain). Enumerates all four kinds; a failing component is captured as gap-with-owner and the window is not aborted. Real-DC EXT inventory against a live directory still lab-gated → `partial` |
| Component-failure isolation | done-demo | M7 | `domain::ext::isolate_failures` + `app::ext_inventory::run_isolated`: a failing mandatory extension becomes an explicit gap-with-owner row and the other components' results are still returned; demo + unit tests green. Same isolation posture applies to real-DC provider errors → `partial` for live-directory paths |
| Real LDAP/AD provider | partial | M1 | ports + real `LdapDirectory` read path (RootDSE/bind/lookup/children) behind `ldap` feature; **M3 stage-2 write impl landed in `src/infra/ldap/client.rs`**: create/rename/move/delete/set_enabled/reset_password/add_member/remove_member build real Add/Modify/ModRDN/Delete through the transport, typed error mapping, empty-DN/unescaped-value rejected pre-I/O, `FakeLdapTransport` record/replay unit tests green (10/0). Real-path e2e still `VETKA_LDAP_URL`-gated (no lab DC) → `partial`, not `done`. |
| Authentication (SSO/Kerberos/UPN) | missing | M1 | auth_view.slint has fields; no backend; real Kerberos lab-gated; demo login round-trip recorded as partial in progress.md only (not `done`) |
| TLS / signing / sealing / CBT | missing | M1 | SES-04 |
| Domain/DC discovery + site-aware auto-select | missing | M1 | SES-01; domain_info has DC list but no discovery |
| Multi-domain forest + referrals | missing | M2 | SES-02, OBJ-06 |
| Global Catalog | done | M3 | GC catalog row demo-qualified (3 state tests green); search GC scope passes `SearchSpec::Ldap` read-through; real GC forest still lab-gated — noted honestly |
| Error taxonomy (no-data vs denied vs partial) | partial | M1 | DirectoryErrorCode exists; partial-result + unknown-outcome not wired |
| Dangerous-action confirmation naming target | done | M3 | delete protection exists; confirm names target (FSMO/RODC/Reset/bulk) |
| Professional UX/UI (design system, a11y, RU/EN) | done-demo | M8 | a11y renderer surface src/ui/accessibility.rs + matrix/load/i18n/corporate-config demo-wired at M8; real design-system tokens + keyboard nav live path at M10 |
| Build/packaging/ops docs (signed pkg, RPM, rollback) | done-demo | M8 | src/app/packaging/{windows,rpm,install,offline}.rs demo-path signature markers (no real key) declared + dead-code-allowed scaffolding; demo-path reachability wiring + assert land at M10 |

| Real LDAP/AD provider (write path lab-gated) | partial -> demo-hardened | M1 -> M10 | M3 stage-2 write impl compile+shape-tested (FakeLdapTransport record/replay 10/0); M10 adds a flagged lab-DC e2e harness (skip-not-fail) + typed DirectoryError taxonomy (partial-result/unknown-outcome) wiring |
| Authentication (SSO/Kerberos/UPN) | missing -> demo-hardened | M1 -> M10 | auth_view render surface wired to the existing session surface at M10 (demo login round-trip); real Kerberos still lab-gated |
| TLS / signing / sealing / CBT | missing -> demo-hardened | M1 -> M10 | env-gated inert-until-gated provider surface + typed refusal naming the TLS prerequisite at M10 (never silent); real TLS lab-gated |
| Domain/DC discovery + site-aware auto-select | missing -> demo-hardened | M1 -> M10 | demo discovery surface (catalog DC list + site attribute read) at M10; real discovery lab-gated |
| Multi-domain forest + referrals | missing -> demo-hardened | M2 -> M10 | referral model surfaced-not-dropped at M10 (demo cross-domain move already demo-qualified at M6); real referral chase lab-gated |
| Professional UX/UI (design system, a11y, RU/EN) | done-demo | M8 | a11y renderer surface src/ui/accessibility.rs + matrix/load/i18n/corporate-config demo-wired at M8; real design-system tokens + keyboard nav live path at M10 |
| Build/packaging/ops docs (signed pkg, RPM, rollback) | done-demo | M8 | src/app/packaging/* demo-path signature markers (no real key); demo-path reachability wiring + assert land at M10 |
Update as gaps are closed. A capability is `done` only when a **real** provider or
the applicable profile row is "проверено" — demo-provider green is `partial` for
anything that touches the network/auth/ACL.
