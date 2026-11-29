# Vetka development handoff

For the next session continuing this work. Read first.

## What this is
Rust/Slint desktop app replacing ADUC. Workspace: `vetka` + `crates/error_handler`.
Target: first production-ready release = **"Demo interface" milestone** (operator
passes console scenarios on the in-memory demo catalog). See `docs/development/roadmap.md`.

## Where we are
- Baseline committed (initial commit, 44 tracked paths, Cargo.lock included).
- Build green; tests green (88 passed, 0 failed), incl. `tests/full_ui_e2e_test.rs`
  (5 scenarios: user-create+properties, OU-create+delete-protection, password-reset
  +unlock, FSMO-transfer+DFL-raise, find+object-picker) — write ops on the demo
  provider are implemented AND e2e-tested through real UI controllers.
- Durable docs created: docs/development/{roadmap,progress,verification,blockers,handoff}.md,
  docs/product/{requirements,feature-matrix}.md, docs/architecture/README.md, docs/decisions/.

## Exact resume point
1. **Binary build**: `cargo build --locked --bin vetka` — confirm the `vetka` binary
   is produced (headless env can't render the Slint window, so build success is the
   verifiable proxy for "working app"). Record in verification.md.
2. **Map spec console scenarios to green tests** so "operator passes console
   scenarios on the demo catalog" is evidenced (search_scenario_* + full_ui_e2e
   already cover the read + write demo flows); close any scenario with no test.
3. Keep LDAP/auth/real-provider/multi-domain/GC/saved-queries explicitly OUT of R1.

## Conventions
- Follow AGENTS.md: don't reformat working code for aesthetics (fmt diffs are pre-existing).
- Rust edition 2024, `cargo fmt`/`clippy`/tests per AGENTS.md §Verification Gates.
- All commits to isolated branch/workspace; `--locked` for builds.

## Known landmines
- `src/app/session.rs` borrow structure: `dispatch_search` held `&mut search` across
  `self.next_request_id()`/`self.dispatch_window()`. Fix pattern: clone snapshot
  inside the borrow scope and release before nested self-borrows. Don't reintroduce.
- Toolbar test uses programmatic `invoke_*` callbacks, not coordinate clicks
  (geometry mismatches). Keep that form.
