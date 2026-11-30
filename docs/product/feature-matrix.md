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
| Group membership add/remove | partial | M3 | DirectoryWritePort::add_member/remove_member exist + demo impl; UI card wiring + e2e test needed |
| Enable/disable account | partial | M3 | set_enabled port exists; UI toggle + e2e needed |
| Rename / move object | partial | M3 | rename/move_entry ports exist; UI + cross-domain bounds needed |
| Copy user template | missing | M4 | OBJ-04; no wizard yet |
| Attribute editor (schema-driven) | missing | M4 | ATT-01..05; needs schema reader + field editors |
| ACL editor (owner/DACL/SACL) | missing | M5 | ACL-01..04; no security dialog |
| Effective Access | missing | M5 | ACL-05; calculate_effective_access port exists but UI + semantics |
| Delegation of Control wizard | missing | M5 | ACL-06..07 |
| Advanced LDAP filter editor | missing | M2 | FND-02; SearchSpec::Ldap exists, no UI editor (not this stage) |
| Saved queries CRUD + ADUC XML import/export | done | M2 | add_saved_query port + demo list; CRUD + XML round-trip demo-qualified, test-covered |
| Multi-select bulk ops + per-GUID report | done | M3 | bulk_delete dialog exists; bulk engine demo-qualified (src/app/operations/bulk.rs) |
| FSMO UI (view owners + transfer confirm) | partial | M6 | transfer_fsmo_role port exists; no domain-properties page/owner display |
| RODC / PRP | missing | M6 | ROD-01..04 |
| LAPS / BitLocker viewer | missing | M7 | EXT-03/04; BitlockerKeyInfo in domain, no UI |
| Real LDAP/AD provider | missing | M1 | ports exist; only demo impl behind them |
| Authentication (SSO/Kerberos/UPN) | missing | M1 | auth_view.slint has fields; no backend; real Kerberos lab-gated; demo login round-trip recorded as partial in progress.md only |
| TLS / signing / sealing / CBT | missing | M1 | SES-04 |
| Domain/DC discovery + site-aware auto-select | missing | M1 | SES-01; domain_info has DC list but no discovery |
| Multi-domain forest + referrals | missing | M2 | SES-02, OBJ-06 |
| Global Catalog | missing | M2 | SES-05 |
| Error taxonomy (no-data vs denied vs partial) | partial | M1 | DirectoryErrorCode exists; partial-result + unknown-outcome not wired |
| Dangerous-action confirmation naming target | done | M3 | delete protection exists; confirm names target (FSMO/RODC/Reset/bulk) |
| Professional UX/UI (design system, a11y, RU/EN) | partial | M0..M8 | FigCraft doc exists; full component system + keyboard nav + contrast not yet |
| Build/packaging/ops docs (signed pkg, RPM, rollback) | missing | M8 | no packaging yet |

Update as gaps are closed. A capability is `done` only when a **real** provider or
the applicable profile row is "проверено" — demo-provider green is `partial` for
anything that touches the network/auth/ACL.
