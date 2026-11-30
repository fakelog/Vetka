---
name: vetka-security-engineering
description: Use when handling credentials, secrets, privileged writes, refusal paths, env gating, or the security surface of the app. Triggers on secret, password, credential, bind DN, refusal, deny, AdminSDHolder, gating, inert provider, audit, log hygiene. Complements vetka-acl-delegation (data model) — this is the threat/surface/secrets discipline.
---

# Vetka Security Engineering

The security discipline for the whole app. Distinct from `vetka-acl-delegation`
(which is the SD/ACE/delegation **data model**): this skill governs how secrets,
privileged operations, refusals, and gating are handled everywhere.

## Secrets in memory only

- Bind password lives in `infra::ldap::LdapDirectory::_bind_pw` and is never
  written to logs, diagnostics, exports, or saved queries. `AuthSession`
  (`src/app/session.rs`) never stores credential material — only `AuthKind`
  + display name + `binding` flag.
- `directory::open_real`, `ldap::open`, `lib.rs::ldap_session_factory`,
  `app/verification.rs` all read `VETKA_LDAP_URL`/`VETKA_LDAP_BIND` but never
  persist them. No `VETKA_*` value may appear in a commit, log line, test
  assertion, or fixture.

## Inert-until-gated providers

The real LDAP/AD provider is **inert without the gate** (not just "best
effort"): without the `ldap` feature OR without `VETKA_LDAP_URL`,
`open_real` returns a descriptive `Err` and `ldap_session_factory` returns
`None` (UI falls back to `demo_session_factory`). No network I/O, no panic.
Keep it that way — a provider that phones home without the gate is a
regression. Known gap: `demo_session_factory` is not feature-gated and
`directory::open_real` has a pub leak; do not widen these.

## Refusal must surface, never silent

- AdminSDHolder: a DACL write to a protected principal
  (`Administrator`/`Domain Admins`/`Enterprise Admins`) returns
  `Err(SdPropRefusal)` and **must reach the user** — never a silent
  AdminSDHolder edit.
- FSMO/DFL/active-DC writes on the real provider return `Unsupported` (need a
  real DC, M6). `Unsupported`/`PermissionDenied` are typed `DirectoryError`
  variants, not swallowed strings.
- M3 dangerous-confirm names the target (`bulk_delete` confirm message names
  the target object); destructive ops always confirm with the target named.

## Gate discipline is a security control

The cargo gate (`vetka-rust-engineering`) counts `^warning:` lines against the 27 baseline (it does **not** run under `RUSTFLAGS="-D warnings"`, which would elevate allowed baseline warnings to errors and hide the real count).
New warnings are failures, not noise to suppress. The 27-warning baseline and
the inward-layer test are integrity checks: a cross-layer import
(`ui/*` → `domain`/`infra`) bypasses the intended isolation and is a defect,
not a style nit. Do not `#[allow]` around a gate failure; wire or fix.

## Never reduce scope / bypass acceptance

M3–M9 DoD: each stage ADDs, never reverts earlier changes; never bypass
mandatory acceptance criteria (independent review per milestone, cargo gate,
inward boundary, pilot/RSAT logging for M9). Out-of-scope products (GPO
editor, DNS, sites & replication, forest trusts, Entra ID, MECM, AD Recycle
Bin / fine-grained password policies) must NOT be started.

## Verification

- `git grep -in "VETKA_LDAP" src/ tests/` shows reads only; no value is
  committed or logged.
- A DACL write to a protected principal surfaces `SdPropRefusal` to the UI
  (asserted, not dropped).
- Lab-gated tests skip-not-fail without `VETKA_LDAP_URL`; a skipped test is
  never reported as passed.
- `cargo check` warning count ≤ 27 baseline and the architecture test passes
  after any security change.
