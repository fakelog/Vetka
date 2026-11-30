---
name: vetka-slint-ui
description: Use when creating or editing Slint UI in Vetka: .slint files under ui/, Rust bindings in src/ui/ (dialogs, properties, views, bindings, window_manager), or the software-renderer e2e tests in tests/. Triggers on slint, Slint, MainWindow, dialogs, theme, accessibility.
---

# Vetka Slint UI Engineering

Native UI is Slint 1.19.0 (`=1.19.0`, `default-features=false`, features
`std`, `backend-winit`, `renderer-software`, `compat-1-2`, `accessibility`),
compiled from `ui/main_window.slint` via `build.rs`. UI state lives in Rust
(`src/ui/`) and is driven by `LegacySession<P>` (provider + dispatch +
publish_change + install_refresh + retire closures). There is no display/
Wayland in this environment, so the UI is **verified by tests, never by a
window**.

## File map

- `ui/*.slint` — top-level: `main_window.slint`, `directory.slint`.
- `ui/components/*.slint` — shell, header, toolbar, directory_sidebar,
  workspace_table, context_menu, design (theme tokens), primitives.
- `ui/views/*.slint` — `auth_view`, `home_view` (both are **empty stubs**:
  no real login screen, no domain picker, no credential error states).
- `ui/properties/*.slint` — per-object tabs incl. `security_tab.slint`
  (ACL editor / Effective Access) and `attribute_editor.slint`.
- `ui/dialogs/*.slint` — wizards (new user/group/computer/OU, move, rename,
  bulk delete, delegation, FSMO/DFL, find, object picker, reset password).
- `src/ui/mod.rs` — `slint::include_modules!()` + `run_with<P>` factory.
- `src/ui/{bindings,dialogs,properties,views,navigation,window_manager}.rs`
  — Rust controllers; dialogs expose `*DialogController` traits the e2e
  tests drive.

## Test harness (the only way to "see" the UI here)

Integration tests in `tests/` instantiate a real `MainWindow` on the
software renderer:

```rust
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
slint::slint! { #[edition = "1.19"] ... }
```

`tests/full_ui_e2e_test.rs` drives real controllers (`DeleteConfirmDialog`,
`NewUserWizard`, `FsmoDialog`, `ObjectPicker`, `FindWindow`) through the user
lifecycle. `tests/ui_foundation_test.rs` asserts theme tokens (`silnar`
palette) and layout metrics. `tests/fixtures/ui_foundation.slint` is the
fixture. A `MinimalSoftwareWindow` + manual `WindowAdapter` event pump is
how pointer/keyboard events are fed without a display server.

## Accessibility

The `accessibility` feature is enabled, but the markup has **no real a11y
surface yet**: no `accessible-role`/`accessible-description` on controls, no
visible focus-ring management (focus styling exists in `directory_sidebar`
only), no Tab order, no accesskey/accelerator, no hover/pressed/focus/
selected/disabled/loading/empty/success state machines in Rust — state is
implicit (`is_dirty`, `is_saving`, `catalog_load_state` int codes 0-3).
Treat a11y as debt to be added per-object, not as already delivered.

## Hard constraints

- Never block the GUI thread: directory ops dispatch off-thread through
  `bootstrap::DirectoryRuntime`; `app/ports.rs` traits are all `&self`/
  `&mut self`, `Result<_,DirectoryError>`, no async, no Send/Sync.
- No feature gate separates demo vs live; `demo_session_factory` is not
  gated and `directory::open_real` has a pub leak — do not widen this.
- 49 `.slint` files; imports are relative (`import { X } from "..."`),
  components inherit `Window`/`Rectangle` from `design.slint` theme.

## Verification

- `cargo test --workspace --locked --features ldap` → 0 failures (software
  renderer e2e tests are the UI proof; there is no display smoke test).
- `cargo fmt --all -- --check` clean.
- New UI state modeled as `enum`, not bare `int` codes (per the ADUC-parity plan).
- No new cross-layer import from `src/ui/*` into `domain`/`infra`.
