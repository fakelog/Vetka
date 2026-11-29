# Vetka development handoff

For the next session continuing this work. Read first.

## What this is
Rust/Slint desktop app replacing ADUC. Workspace: `vetka` + `crates/error_handler`.
**The product goal is the full ADUC replacement** (`docs/product/requirements.md`),
not the demo interface. M0 (demo interface) is the first checkable stage and is
**done**; the current milestone is **M1 — real LDAP/AD provider + auth + TLS**.

## Where we are (2026-11-29)
- M0 exit verified: `cargo build --locked --bin vetka` GREEN → `/tmp/cargo-target/debug/vetka`;
  `cargo test --workspace --locked` 88 passed / 0 failed (5 e2e scenarios incl. write
  ops on the demo provider).
- Durable docs created and committed; roadmap/feature-matrix rewritten to the **full**
  capability set (LDAP/AD, auth, TLS, multi-domain, GC, ACL/delegation/effective,
  saved queries + XML round-trip, bulk, FSMO, RODC, LAPS/BitLocker, packaging).
- Demo provider (`src/infra/demo/mod.rs`) implements the existing
  `DirectoryReadPort`/`DirectoryWritePort` + `DirectoryReader`/`DirectoryEditor`
  traits. **No real LDAP provider exists yet — that is M1.**
- `src/app/ports.rs` already defines the provider contract (`DirectoryReadPort`,
  `DirectoryWritePort`) — a real provider must implement these same traits.

## Exact resume point
1. **M1 start**: create `src/infra/ldap/mod.rs` (or `vetka-ldap` crate) implementing
   `DirectoryReadPort` against a real LDAP directory (RootDSE → naming contexts →
   search). Keep `DemoDirectory` as the offline test double. Do not touch the UI
   ports.
2. Add an **isolated-lab** integration test path: tests that need a real DC are
   gated behind an env flag (`VETKA_LDAP_URL` + `VETKA_LDAP_BIND`) and **skipped**
   (not failed) when absent — never pointed at a corporate domain.
3. Auth session type in `src/app/session.rs`: SSO/UPN/`DOMAIN\user` profile without
   stored password; logout clears state. No secret in logs/diagnostics.
4. Update `docs/development/progress.md` + `docs/product/feature-matrix.md` as each
   M1 exit criterion is met.

## Conventions
- Follow AGENTS.md §Scope Integrity: do not shrink the capability set to make a
  milestone look done. M0 completion does NOT satisfy the task; M1→M9 are mandatory.
- Rust edition 2024, `cargo fmt`/`clippy`/tests per AGENTS.md §Verification Gates.
  Pre-existing fmt diffs are not a blocker, but **new** code must not add warnings.
- All commits to an isolated branch; `--locked` for builds.
- Independent review of each milestone's diff (not implementer self-sign-off).

## Known landmines
- `src/app/session.rs` borrow structure: `dispatch_search` held `&mut search` across
  `self.next_request_id()`/`self.dispatch_window()`. Fix pattern: clone snapshot
  inside the borrow scope and release before nested self-borrows. Don't reintroduce.
- Toolbar test uses programmatic `invoke_*` callbacks, not coordinate clicks
  (geometry mismatches). Keep that form.
- Flatpak clang blocker from prior memory does NOT apply in this environment
  (cargo build works with `clang` + `-fuse-ld=/bin/wild` via `~/.cargo/config.toml`,
  target-dir `/tmp/cargo-target`).
- No display/wayland in this session — UI is verified via 88 tests (incl. e2e UI
  controller tests), not by launching the window. FigCraft `open_file` on
  `docs/Vetka-directory.figcraft` works for design-doc reading; visual comparison
  needs a display and is a recorded blocker, not a reason to stop M1.
