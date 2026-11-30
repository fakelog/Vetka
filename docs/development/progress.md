# Vetka development progress

Durable snapshot of what is done and what is in flight. Update at each milestone.

## Product goal
**Full ADUC replacement** (`docs/product/requirements.md`), not a demo interface.
M0 is the first checkable stage and is complete; the current milestone is **M3** (stage 1 landed).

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

## M3 — Auth session + GC/saved-queries/advanced-filter rows: IN PROGRESS (stage 1 landed, commit e734901)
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
- GC/advanced-filter rows: partial (no GC provider, no filter editor UI).
- Network/auth/ACL rows: honestly `partial`/`missing` (no real DC, no Kerberos,
  no ACL editor).
- Independent review of M1+M2+M3-stage-1 diff open (not implementer sign-off).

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
