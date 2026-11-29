# Vetka development roadmap

Living roadmap. The authoritative source for scope is `docs/Vetka-ADUC-Roadmap.md`
(M0-M9, 42-71 weeks) and `docs/Vetka-ADUC-Spec.md`; this file narrows that to the
**first production-ready release** that is actually achievable and checkable in the
current codebase.

## Guiding principle

ADUC parity is a multi-year effort. The first shippable result is intentionally
**narrow**: an operator-facing directory console that runs against an in-memory
demo catalog and lets a console operator complete the core read/organise scenarios
end-to-end without a domain controller. This matches "M0: interface on demo data /
operator passes console scenarios on the in-memory demo catalog before M1".

## Release 1 — "Demo interface" (target: first production-ready release)

Scope: complete the **read/organise console scenarios on the in-memory demo
catalog** through the real UI. No writes to a real directory, no LDAP, no
authentication — those are later milestones.

### In scope (must all pass)
1. Catalog tree of containers (domain/OU/Users/Computers/...) built from the demo
   provider; expand/collapse; navigate into containers.
2. Object list for the selected container with columns (name, type, description)
   with working sort.
3. Property inspector for a selected object: tabs (Object/MemberOf/etc.) with
   fields routed through `IPropertySource` from the demo provider.
4. Search box: substring match on name, type, description; clear; results feed
   the same list/inspector.
5. Toolbar Back/Forward/Up/End session history navigation.
6. Console scenario wiring (`start_console_scenario`, `request_scenario_step`,
   `ConsoleScenarioCallback`) so an operator walks spec scenarios step-by-step.

### Also in scope (demo-provider write ops — already implemented + e2e-tested)
- New user wizard (full name, logon/pre-win2000 name, password, must-change-pwd),
  OU creation with accidental-deletion protection, attribute Apply, delete with
  protection + unprotect flow, password reset + unlock, FSMO role transfer, DFL raise,
  Find window, Check Names object picker.
- Verified by `tests/full_ui_e2e_test.rs` (4 scenarios, all green).

### Out of scope (Release 1)
- LDAP/real directory provider, authentication, TLS, signing/encryption.
- Multi-domain forest, GC, saved queries, advanced/security columns.

### Acceptance criteria (verifiable)
- `cargo build --locked --bin vetka` succeeds.
- `cargo test --workspace` — all green, 0 failures.
- The built app launches (`--demo` default) and shows the catalog tree.
- `cargo test --workspace` includes `tests/full_ui_e2e_test.rs` (4 scenarios:
  user creation+properties lifecycle, group/OU creation+deletion protection,
  password reset+unlock, FSMO transfer+DFL raise, find window+object picker).
- At least one operator console scenario (from the spec) can be started and
  advanced through its steps via the real UI callbacks without a panic.
- `docs/development/verification.md` records the commands actually run + output.

## Beyond Release 1 (later milestones, not now)
- M0.5 write-ops in demo (create user/OU, edit attributes) — only after read is
  fully verifiable.
- M1+ real LDAP provider, auth.
