# Vetka product requirements (Release 1)

Product: ADUC-replacement directory console. Authoritative spec: `docs/Vetka-ADUC-Spec.md`.
This file states the **minimum for the first production-ready release**.

## Problem
ADUC is Windows-only GUI. Vetka gives operators a cross-platform (Rust/Slint)
console for directory administration. Real LDAP is later; Release 1 proves the
interface and console-scenario flow on an in-memory demo catalog.

## Target user
Console operator who navigates a directory tree, inspects object properties,
searches, and walks standard AD admin scenarios step-by-step.

## Release 1 must (MVP)
1. Run against the in-memory demo provider (no domain controller needed).
2. Show an expandable catalog tree of containers (domain/OU/Users/Computers/...).
3. Show an object list for the selected container (name, type, description) with sort.
4. Show a property inspector for a selected object (tabs + field routing).
5. Search by substring across name/type/description; clear; results reuse list+inspector.
6. Toolbar history: Back / Forward / Up / End session.
7. Drive at least one spec console scenario through the real UI without panic.

## Release 1 must NOT (out of scope)
- Real LDAP/GC provider, authentication, TLS, signing/encryption.
- Object create/edit/delete, password reset, group membership changes, move/rename.
- Multi-domain forest, saved queries, advanced/security columns.

## Acceptance
- `cargo build --locked --bin vetka` green.
- `cargo test --workspace` 0 failures.
- App launches (`--demo`).
- One spec console scenario completes its steps via the real UI callbacks.

## Non-functional
- Async I/O on a single background thread (already in codebase contract).
- Accessible Slint UI (theme, keyboard nav) as the platform allows.
