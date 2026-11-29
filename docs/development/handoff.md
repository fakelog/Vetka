# Vetka development handoff

For the next session continuing this work. Read first.

## What this is
Rust/Slint desktop app replacing ADUC. Workspace: `vetka` + `crates/error_handler`.
**The product goal is the full ADUC replacement** (`docs/product/requirements.md`),
not the demo interface. M0 (demo interface) is the first checkable stage and is
**done**; the current milestone is **M3 — auth session + GC/saved-queries/advanced-filter rows + write ops/bulk**.

## Where we are (2026-11-29)
- M0 exit verified: `cargo build --locked --bin vetka` GREEN → `/tmp/cargo-target/debug/vetka`;
  `cargo test --workspace --locked` 88 passed / 0 failed (5 e2e scenarios incl. write
  ops on the demo provider).
- M1 done: real `LdapDirectory` behind `ldap` Cargo feature (RootDSE, naming contexts,
  simple bind, TLS via ldaps:// URL). `directory::open_real(url,bind,tls)` inert unless
  `VETKA_LDAP_URL` set. Isolated-lab gated test skips without a lab DC. 92 tests green.
- M2 done: `DirectoryRuntime<P>` generic over provider; `DirectoryLifecycle` trait +
  impls for `SessionDirectory` + `LdapDirectory`; `Rc<P>` blanket impls for all three
  port traits; `ldap_session_factory()` feature-gated. Architecture boundary test green.
- Durable docs created and committed; roadmap/feature-matrix rewritten to the **full**
  capability set (LDAP/AD, auth, TLS, multi-domain, GC, ACL/delegation/effective,
  saved queries + XML round-trip, bulk, FSMO, RODC, LAPS/BitLocker, packaging).
- Demo provider (`src/infra/demo/mod.rs`) implements the existing
  `DirectoryReadPort`/`DirectoryWritePort` + `DirectoryReader`/`DirectoryEditor`
  traits. Real provider (`src/infra/ldap/`) implements the same ports; writes return
  `Unsupported` until M3.

## Exact resume point
1. **M3 start**: auth session (SSO/UPN/`DOMAIN\user`, no stored password, logout clears).
2. GC/saved-queries/advanced-filter rows from feature-matrix.
3. Write ops/bulk: `DirectoryWritePort` impls for `LdapDirectory` (currently all
   return `Unsupported`).
4. Independent review of M1+M2 diff (630 lines, `/tmp/vetka-m1m2.diff`) — not
   implementer self-sign-off.
5. Update `docs/development/progress.md` + `docs/product/feature-matrix.md` as each
   M3 exit criterion is met.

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
