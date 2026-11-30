---
name: vetka-authentication
description: Use when touching auth, login, logout, session, bind, SSO, UPN, DomainUser, VETKA_LDAP bind, or TLS/credential error paths in src/app/session.rs, src/lib.rs, src/app/verification.rs. Triggers on auth, authentication, login, sso, kerberos, bind, credential.
---

# Vetka Authentication

Vetka's auth model is deliberately thin and **credential-material-free at rest**.
This skill is the honest map of what exists; it is not a Kerberos guide because
the codebase has no Kerberos/SSPI/GSSAPI/SPNEGO/SASL implementation (none in
`Cargo.lock`, none in `src/`). Do not assume Windows integrated auth exists.

## Session model (`src/app/session.rs`)

`AuthKind` enum drives the title-bar display name only — it never stores a
secret:

- `None` (default) — not authenticated.
- `Sso` — "Windows single sign-on (current user, no credential material)".
  `login_sso_for_demo`/`login_sso` set `display_name` only; there is no real
  SSO ticket acquisition in this tree.
- `Upn(String)` — explicit `user@realm`; "password held only in memory for
  the bind call".
- `DomainUser { domain, user }` — explicit `DOMAIN\user`, same in-memory rule.
- `binding: bool` — true while a bind is in flight; `is_authenticated` is
  false when `binding` or kind is `None`.

`login_*`/`logout` mutate `AuthSession` (display name + kind); `logout`
clears **all** state so no credential survives. `begin_bind`/`end_bind` mark
the in-flight window. Secrets are never written to `AuthSession` fields.

## Where the real bind happens

The actual LDAP simple bind is in `src/infra/ldap/client.rs::open` (see
`vetka-active-directory-ldap`). The password is passed as the bind secret and
held only in memory (`_bind_pw: String`) for the session lifetime; it is
never written to logs, diagnostics, exports, or saved queries. `session.rs`
never sees the password — only the post-bind `AuthKind`.

## Environment gating

Real auth requires the `ldap` feature AND `VETKA_LDAP_URL` (+
`VETKA_LDAP_BIND` when a bind is required). Without them the real provider is
inert (`open_real` returns a descriptive error, `ldap_session_factory` returns
`None`, UI falls back to the demo factory). Lab tests gate on these vars and
**skip, never fail**, when absent. `src/app/verification.rs` is the canonical
example of the skip-not-fail pattern.

## Error semantics (M1 acceptance, owed)

Distinct errors are owed for: bad credentials, expired ticket, unreachable
KDC, and TLS refusal (invalid cert / untrusted CA / no signing when required).
Today these collapse into `String` errors (no thiserror). When adding auth
error paths, return typed `DirectoryError` variants, keep secrets out of the
message, and never log the bind DN's password.

## Hard constraints

- No credential material in `AuthSession`, logs, diagnostics, exports, or
  saved queries — ever.
- Demo SSO is a stub (`display_name` only); do not present it as real SSO in
  docs or tests.
- Lab-gated tests skip-not-fail; a skipped test is never reported as passed.
- AuthView/HomeView are empty stubs — no real login screen exists yet.

## Verification

- `git grep -n "password\|_bind_pw\|secret"` in auth-touched files shows no
  secret persisted to disk/log (only in-memory fields).
- A lab test run without `VETKA_LDAP_URL` reports skips, not failures.
- New auth error paths are typed (`DirectoryError`), not bare `String`.
