---
name: vetka-ux-accessibility
description: Use when designing or changing any user-facing surface: dialogs, wizards, catalog/workspace views, theme tokens, focus/keyboard, empty/error/loading states, a11y attributes in ui/*.slint or src/ui/*. Triggers on UX, accessibility, focus, keyboard shortcut, dialog, wizard, theme, state machine, empty state.
---

# Vetka UX & Accessibility

Vetka's UI is Slint (`vetka-slint-ui`). This skill is the UX debt map and the
state-model rules — what is **missing** is as important as what exists, because
agents will otherwise claim a11y/UX that isn't there.

## The honest state of accessibility

The `accessibility` Slint feature is compiled in, but **no real a11y surface
exists**: no `accessible-role`/`accessible-description` on controls, no visible
focus-ring management (focus styling exists only in `directory_sidebar`), no Tab
order, no accesskey/accelerator, no hover/pressed/focused/selected/disabled/
loading/empty/success state machines in Rust bindings. State is implicit
(`is_dirty`, `is_saving`, `catalog_load_state` int codes 0-3,
`catalog_empty_reason` 0-3). Design tokens exist (`design.slint` theme:
`silnar` palette, shell widths) but there are no density tokens (compact/
comfortable row-height scale).

## Known UX gaps (`docs/ux-gaps.json` — authoritative)

Architecture: `int`-coded load/empty states instead of enums; legacy String vs
`DirectoryError`; `Rc<RefCell>` composition single-threaded; `AuthView`/
`HomeView` in `src/ui/views/mod.rs` are **empty stubs** (no real login screen,
no domain picker, no credential error states).

Functional (missing entirely): saved-queries UI, query designer, multi-tab
property windows (`WindowManager` single-instance per key), right-click context
menu on catalog rows (only sidebar right-click at hardcoded coords), 'Find' in
toolbar (only `on_open_find`), New-Task wizard, bulk-ops UI (0/6 in e2e),
drag-select (0/3), clipboard cut/copy/paste visual feedback beyond status text,
undo/redo UI (engine has history, no toolbar buttons, no Ctrl+Z), responsive/
DPI/theme tokens, keyboard shortcut system (only pointer `click_toolbar` at
hardcoded x/y + DownArrow/Return in one test), visible focus ring, empty-state
illustrations, error-recovery UI beyond `set_status("Не удалось...")`, retry
buttons, inline validation errors in wizards (only password mismatch implied).

UX (partial): catalog_tree has hover but no pressed state; selected state is
'current' only (no visual selected for non-current rows, no multi-select tree
representation); disabled state missing; focus ring present but no visible
indicator when sidebar collapsed (tree-visible=false).

## Rules for UX work

- Move UI state from `int` codes to `enum` states (per the ADUC-parity plan);
  do not add new bare int codes.
- Every new dialog/wizard gets real `accessible-role`/`accessible-description`
  (the feature is enabled — use it) and a keyboard path, not pointer-only.
- Destructive ops confirm with the target named (M3 `bulk_delete` pattern).
- Verify via `tests/full_ui_e2e_test.rs` software-renderer scenarios — there is
  no display to eyeball. Add an e2e case for each new interaction.
- AuthView/HomeView emptiness is tracked debt; do not paper over it by claiming
  a login screen exists.

## Verification

- `cargo test --workspace --locked --features ldap` → 0 failures; new UX has a
  corresponding e2e scenario in `tests/`.
- No new bare `int` state code added (grep for new `catalog_load_state`-style
  raw ints vs an `enum`).
- New interactive control has at least one software-renderer test asserting
  behavior, and an `accessible-*` attribute where the Slint widget supports it.
- `docs/ux-gaps.json` updated when a tracked gap is closed (row removed/changed).
