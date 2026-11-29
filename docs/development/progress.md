# Vetka development progress

Durable snapshot of what is done and what is in flight. Update at each milestone.

## Release 1: "Demo interface" (in progress)

### Done
- Rust/Slint workspace builds green (`cargo build --locked --bin vetka`); real
  executable produced at `/tmp/cargo-target/debug/vetka` (504 MB ELF). Cargo
  target-dir is `/tmp/cargo-target` per `~/.cargo/config.toml` (clang +
  `-fuse-ld=/bin/wild`); the Flatpak clang blocker from prior memory does NOT
  apply in this environment.
- Session/dispatch search borrow errors (E0499) fixed in `src/app/session.rs`.
- All tests green: 59 lib + integration (1+6+7+5+10) = 88 passed, 0 failed
  (was 1 failing toolbar test; rewritten to use programmatic invoke_* callbacks).
- Catalog tree/model (directory.rs), object list (object_list.rs), property
  inspector with tab + field routing (properties.rs), search session/scanner/
  matcher/merger (search/), operations, wizards (stub), session dispatch.
- Console scenario engine (`start_console_scenario`, `request_scenario_step`,
  `ConsoleScenarioCallback`) wired to demo event loop.
- Git baseline: initial commit (44 tracked paths), identity `vetka-dev@local.invalid`.
- Durable docs scaffolding created (docs/development/{roadmap,progress,...}).

### In progress
- Confirm `cargo build --locked --bin vetka` produces the binary in this headless
  env (launch can't render a window here; build success + e2e UI-controller tests
  are the verifiable proxy for "working app").
- Map each spec console scenario to a concrete green test in the suite so
  "operator passes console scenarios on demo catalog" is evidenced, not asserted.

### Blockers
- None hard. The Flatpak clang linker blocker from a prior memory does **not**
  apply in this environment (cargo build works fine here).

### Next actions
1. Run `cargo build --locked --bin vetka` and confirm launch is possible in this
   headless env (or via a smoke test), recording output in verification.md.
2. Identify which spec console scenarios are wired and whether any fails/panics.
3. Close remaining read-scenario gaps; keep writes out of scope for Release 1.
