# Vetka feature matrix (ADUC parity tracking)

Rows: ADUC capabilities. Status: `done` / `partial` / `missing` / `later`.
Release 1 scope = demo-interface read/organise subset (see `docs/development/roadmap.md`).

| Capability | Status | Notes |
|---|---|---|
| Catalog tree (containers, expand/collapse, navigate) | done | src/app/catalog/, directory.rs |
| Object list (name/type/description + sort) | done | object_list.rs |
| Property inspector (tabs + field routing) | done | properties.rs (IPropertySource) |
| Search (substring name/type/description, clear) | done | search/ session+scanner+matcher+merger; free-search arm routed |
| Toolbar Back/Forward/Up/End session | done | invoke_* callbacks (test uses programmatic form) |
| Console scenario coverage | done | realized as search_scenario_* + full_ui_e2e tests (see verification.md) |
| Scenario step completion against real UI | done | full_ui_e2e_test.rs drives real UI controllers via invoke_* on software renderer |
| Expand/collapse rendering | done | semantic + pointer tests green |
| New user wizard + properties Apply | done | e2e-tested (full_ui_e2e_test.rs) |
| OU create + accidental-deletion protection + delete | done | e2e-tested |
| Password reset + account unlock | done | e2e-tested |
| FSMO role transfer + DFL raise | done | e2e-tested |
| Find window + Check Names object picker | done | e2e-tested |
| Group membership add/remove | later | out of R1 |
| Enable/disable account | later | out of R1 |
| Rename / move object | later | out of R1 |
| LDAP / real provider | later | out of R1 |
| Authentication / TLS | later | out of R1 |
| Multi-domain / GC / saved queries | later | out of R1 |

Update as gaps are closed. `done` here means implemented + covered by a passing test,
not merely present in code.
