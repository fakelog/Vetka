---
name: vetka-performance
description: Use when a change touches hot paths, catalog/search/property rendering, directory dispatch, Rc/RefCell/clone patterns, or build/perf measurement. Triggers on performance, perf, hot path, clone, Rc<RefCell>, dispatch, off-thread, software renderer, cargo bench, profile.
---

# Vetka Performance Engineering

Vetka is a single-threaded, off-GUI-thread-dispatch desktop app. Performance
work here is about keeping the GUI thread unblocked and avoiding needless
allocation/cloning in the catalog/search/property paths — not about
concurrency (there is none: no async, no tokio, no Send/Sync).

## The dispatch contract (the perf rule that matters most)

- `bootstrap::DirectoryRuntime` runs directory ops **off the GUI thread**; the
  UI only calls `publish_change`/`install_refresh`/`retire` closures back on
  the Slint thread. `app/ports.rs` traits are `&self`/`&mut self`,
  `Result<_,DirectoryError>`, no async, deliberately not Send/Sync.
- Never move a directory op (network or demo) onto the GUI thread. A blocking
  LDAP call on the Slint thread is a correctness + perf bug.
- `Rc<RefCell<>>` composition is the existing pattern and is **unsound for
  multi-worker** (`RefCell<LdapConn>` flagged in `docs/ux-gaps.json`). Keep
  it single-threaded; if cross-thread use is genuinely required, replace with
  `Arc<Mutex<>>` with an explicit Send/Sync proof (the ADUC-parity plan's
  direction), not a silent `RefCell` share.

## Known hot surfaces

- Catalog rows / state (`src/app/catalog/`, `src/ui/bindings/catalog.rs`):
  GC/root/children read-through on expand; avoid cloning the whole catalog on
  every publish.
- Search (`src/app/search/`): resolve + filter; the demo path filters in
  memory — keep it O(rows) per keystroke, not O(rows^2).
- Properties editor (`src/ui/properties/*`): attribute rows re-render on
  draft; batch `publish_change` once per operation, not per attribute.
- `slint::include_modules!()` compiles all 49 `.slint` files into the binary
  at build time — build perf, not runtime; `cargo check` is the gate.

## Measurement (objective, not vibes)

- Gate-level perf signal is the cargo gate timing + binary size in
  `docs/development/verification.md` (M0 binary 504 MB ELF at
  `/tmp/cargo-target/debug/vetka`, target-dir `/tmp/cargo-target` via
  `~/.cargo/config.toml`, clang + `-fuse-ld=/bin/wild`). A regression that
  inflates the debug binary materially or pushes `cargo check` warnings over
  the 27 baseline is a defect.
- No benchmark harness exists (no criterion/flamegraph). Do not invent
  perf numbers; measure with `cargo build` timing / `ls -lh` on the binary /
  `cargo check` warning delta. If a perf claim is needed, add a repeatable
  measurement, not a prose assertion.

## Build environment note

The fast linker (`/bin/wild`) and `/tmp/cargo-target` are host-configured;
milestone agents inherit them. Do not change `build.rs` to re-parse
`ui/main_window.slint` per-file or add build-time network calls.

## Verification

- `cargo check --workspace --locked --features ldap` warning count ≤ 27 and
  exit 0 after a perf change (no new dead/alloc-heavy path left unwired).
- No new `RefCell` shared across threads without an explicit Send/Sync proof.
- Any claimed perf improvement cites a repeatable measurement (build time /
  binary size / warning delta), not prose.
- GUI-thread-blocking LDAP/demo calls are absent from `src/ui/*` paths.
