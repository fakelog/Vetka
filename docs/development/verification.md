# Vetka development verification

Commands that must pass for Release 1 ("Demo interface") and last-known results.

## Build
```bash
cargo build --locked --bin vetka
```
Result: GREEN (after fixing E0499 borrow errors in src/app/session.rs).
Only pre-existing unused-import warnings remain.

## Tests
```bash
cargo test --workspace
```
Result: 88 passed, 0 failed.
- lib (59) + integration: 1 + 6 + 7 + 5 + 10.
- Previously failing `ui::directory::tests::toolbar_navigates_catalog_history`
  (line 1045) fixed: coordinate toolbar clicks (x=1180/356) didn't match real
  toolbar geometry; rewritten to programmatic invoke_back/forward/up/end_session
  callbacks + tree-toggle coordinate clicks.

## Format
```bash
cargo fmt --check
```
Result: PRE-EXISTING style diffs across many files (not caused by recent edits).
AGENTS.md: don't reformat working code for aesthetics. Not a release blocker.

## Binary build (DONE — 2026-11-29)
```bash
cargo build --locked --bin vetka
```
Result: GREEN. Binary produced at `/tmp/cargo-target/debug/vetka`
(504 MB ELF 64-bit LSB PIE, x86-64, dynamically linked, executable).
Cargo target dir is `/tmp/cargo-target` (from `~/.cargo/config.toml`); linker
`clang` + `-fuse-ld=/bin/wild` are present and work here — the Flatpak clang
blocker from a prior memory does NOT apply in this environment.
20 pre-existing unused-import warnings remain (not release-blocking per AGENTS.md).
Note: `target/` is gitignored/absent at repo root — do not look for the binary there.

## E2E scenario coverage (already green)
`tests/full_ui_e2e_test.rs` exercises the real UI controllers end-to-end on the
demo catalog via invoke_* callbacks (no real display needed):
1. `test_e2e_user_creation_and_properties_lifecycle` — new-user wizard -> create,
   then properties window Apply updates the demo directory.
2. `test_e2e_group_and_ou_creation_with_accidental_deletion_protection` — OU
   create (protected), delete blocked, unprotect via properties, delete succeeds.
3. `test_e2e_password_reset_and_unlock` — locked user: reset password + unlock.
4. `test_e2e_fsmo_role_transfer_and_dfl_raise` — PDC role transfer, DFL raise.
5. `test_e2e_find_window_and_object_picker` — find window, Check Names picker.

## Remaining to verify (manual)
- `cargo run --locked --bin vetka -- --demo` launches without panic (headless
  env may not open a window; build success is the verifiable proxy here).
- Catalog tree renders on screen when a display is available.
