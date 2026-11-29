# Vetka development verification

Commands that must pass at each milestone, and last-known results.
**A milestone is done only when its own exit criteria pass** (see roadmap.md).
M0 exit is recorded; it does not satisfy the overall product goal.

## M0 exit (recorded 2026-11-29)
```bash
cargo build --locked --bin vetka
```
Result: GREEN. Binary at `/tmp/cargo-target/debug/vetka` (504 MB ELF).
Cargo target-dir is `/tmp/cargo-target` per `~/.cargo/config.toml` (clang +
`-fuse-ld=/bin/wild`); the Flatpak clang blocker from prior memory does NOT apply.

```bash
cargo test --workspace --locked
```
Result: 88 passed, 0 failed.
- lib (59) + integration: 1 + 6 + 7 + 5 + 10.
- `tests/full_ui_e2e_test.rs` (5 scenarios): user creation+properties lifecycle,
  OU create+delete-protection, password reset+unlock, FSMO transfer+DFL raise,
  find window+object picker — all green through real UI controllers.

## M1 exit (current milestone — not yet met)
```bash
cargo build --locked --bin vetka          # must stay green
cargo test --workspace --locked            # 0 failures; lab-gated tests SKIP when no DC
```
Additional M1 evidence required:
- A real LDAP session connects to an isolated lab DC and reads one object via
  `DirectoryReadPort::lookup` — OR a recorded blocker explains why not in this env.
- Auth failure modes (bad creds / expired ticket / unreachable KDC) are distinct
  errors; no secret in logs/diagnostics.
- TLS refusal paths (invalid cert, untrusted CA, no signing when required) tested.

## Format
```bash
cargo fmt --check
```
Result: PRE-EXISTING style diffs across many files (not caused by recent edits).
AGENTS.md: don't reformat working code for aesthetics. **Not** a release blocker,
but new milestone code must not introduce new warnings.

## Lab-gated tests (M1+)
Tests that need a real DC are gated on `VETKA_LDAP_URL` + `VETKA_LDAP_BIND`.
When the env vars are absent they are **skipped, never failed**.
They are never pointed at a corporate domain.

## Known non-blockers
- 20 pre-existing unused-import warnings (not release-blocking per AGENTS.md).
- No display in this session: UI verified via 88 tests incl. e2e UI-controller
  tests; visual FigCraft comparison needs a display (recorded blocker).
