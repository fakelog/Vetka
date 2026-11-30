---
name: vetka-active-directory-ldap
description: Use when touching LDAP/AD provider code or tests: src/infra/ldap/, src/directory.rs, src/lib.rs ldap_session_factory, the ldap Cargo feature, VETKA_LDAP env vars, RootDSE, simple bind, FakeLdapTransport, DemoDirectory. Triggers on ldap, LDAP, AD, Active Directory, directory provider, bind, RootDSE.
---

# Vetka Active Directory & LDAP

Vetka talks to AD over LDAP only. There is **no Kerberos/SSPI/GSSAPI/SPNEGO/
SASL** in this codebase (verified: no such crate in `Cargo.lock`, no such
symbol in `src/`). Auth is LDAP **simple bind**; SSO/UPN/DomainUser are
session-state only (`src/app/session.rs`) until a real bind path exists.

## Provider model

- `src/infra/ldap/client.rs` — real `LdapDirectory` behind the `ldap` feature.
  Wraps `ldap3` (`LdapConn`, `LdapConnSettings`, `LdapScope`, `SearchEntry`).
  Transport is `RefCell<LdapTransport>` (single-threaded; `Real(LdapConn)` in
  prod, `Fake(FakeLdapTransport)` in tests).
- `src/infra/ldap/mod.rs` — `open(url, bind, tls)`, and the lab-gated
  integration test `ldap_open_reads_rootdse_in_isolated_lab`.
- `src/directory/mod.rs` — `open_real` env-gated facade; `DemoDirectory` is
  the always-on default.
- `src/lib.rs` — `demo_session_factory()` (unconditional) vs
  `ldap_session_factory()` (`#[cfg(feature="ldap")]`, returns `None` without
  the env var so the caller falls back to demo).

## Connection protocol (authoritative order)

1. URL must be non-empty after trim or `open` returns `"LDAP URL is empty"`.
2. `ldaps://` prefix selects TLS via `LdapConn::with_settings`; plain uses
   `LdapConn::new`. TLS refusal paths (bad cert / untrusted CA) are expected
   M1 evidence, not yet wired to distinct errors.
3. **RootDSE read happens BEFORE bind** (anonymous RootDSE is allowed on AD):
   `namingContexts`, `defaultNamingContext`, `rootDomainNamingContext`,
   `supportedCapabilities`, `supportedControl`, `supportedLDAPVersion`,
   `serverName`, `isGlobalCatalogReady`, `domain/forest/controllerFunctionality`.
4. Bind: `conn.simple_bind(bind, "")` only when `bind.trim()` non-empty;
   empty bind = anonymous. The password argument is `""` — the real secret
   is held in memory only (`_bind_pw`), never logged/exported/diagnostics.

## Lab gating (never widen)

Real-DC code is inert unless BOTH are set, pointing at an **isolated lab DC**
(never a corporate domain):

- `VETKA_LDAP_URL` (e.g. `ldaps://dc1.vetka.example`)
- `VETKA_LDAP_BIND` (bind DN or UPN; optional — empty = anonymous)

Without the `ldap` feature or without the vars, `open_real`/`ldap_session_factory`
return a descriptive `Err`/`None` — no network I/O, no panic. Lab-gated tests
**skip (never fail)** when the vars are absent, and are never reported as
passed. `DirectoryReadPort::lookup` over real LDAP is the M1 acceptance
evidence; `find`/`calculate_effective_access`/`saved_queries` and all writes
are `Unsupported` on the real provider until later milestones.

## Test double

`FakeLdapTransport` (cfg(test)) is a record/replay table: each write method
records `(request_type, dn)` and returns success. Empty-DN / unescaped-filter
rejections happen **before** any entry is appended (asserted by unit tests).
`FakeLdapTransport::requests` is the inspection handle; never add a real
network call to a `cfg(test)` path.

## Verification

- `cargo check --workspace --locked --features ldap` → 0 errors.
- With `VETKA_LDAP_URL`/`VETKA_LDAP_BIND` unset, `cargo test --workspace
  --locked --features ldap` shows lab tests **skipped**, none failed.
- No new `VETKA_*` env var is read without a matching skip-safe test path.
- No Kerberos/SSPI crate added without a superseding design decision.
