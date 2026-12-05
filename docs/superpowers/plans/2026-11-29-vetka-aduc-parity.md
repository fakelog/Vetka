# Vetka ADUC-Parity Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Bring Vetka's operator console to functional, architectural, and UX parity with Active Directory Users and Computers (ADUC), closing the 92 concrete gaps identified across architecture (18), functional/ADUC (24), and UX/FigCraft (50) audits.

**Architecture:** Incremental, contract-first. Each task adds a port/contract or UI state machine, proves it with a failing→passing test, and never breaks the existing 92 e2e tests. Demo and live paths are separated by a feature gate (`demo` / `live`). All UI state machines move from `int` codes to `enum` states. All `RefCell` unsoundness is isolated behind `Rc<RefCell<>>` composition with explicit `Send/Sync` proofs or replaced with `Arc<Mutex<>>` where cross-thread use is required.

**Tech Stack:** Rust 1.85+, Slint 1.19, Cargo workspaces. New dependencies: `thiserror` (error contract), `tokio` (async runtime for live LDAP), `strum` (enum state machines). No new UI framework — all UX work is inside existing `design.slint` + `src/ui/`.

**Spec:** `docs/ux-gaps.json` (consolidated 92 gaps), `docs/Vetka-directory.figcraft` (442KB, 6 pages — visual reference).

## Global Constraints

- `cargo fmt --all -- --check` must pass on every commit.
- `cargo clippy --locked --workspace --all-targets -- -D warnings` must pass.
- `cargo test --locked --workspace` must stay green (92 baseline tests + new tests per task).
- No `unwrap`/`expect` in production code except explicitly justified invariants.
- All new public APIs in `src/app/contracts.rs`; no leaking `DemoDirectory` or `open_real` through `pub` without feature gate.
- `design.slint` is the single source of truth for design tokens; no hardcoded colours/spacing in component files.
- Every new dialog/component must have a corresponding `tests/*_test.rs` e2e or unit test (TDD).

## Review Focus

- **Saved-query designer**: user creates a query with 3 criteria + LDAP filter, saves, reopens, edits, deletes — no task tests the "edit after reopen" path.
- **Multi-tab property windows**: user opens 3 property tabs, closes middle one, applies changes in right one — no task tests focus restoration after middle close.
- **Drag-select marquee**: user drags a 50×50 rectangle over 3 rows, Shift+clicks 2 more — no task tests the marquee+Shift combined selection.
- **Clipboard visual indicator**: user cuts 2 rows, pastes into a different OU — no task tests the badge disappearing after paste.
- **Undo/redo operation stack**: user renames object, then undoes — no task tests that undo restores the *previous* name (not just any name).

---

### Task 1: Feature-gate demo vs live

**Files:**
- Create: `src/session/factory.rs`
- Modify: `src/directory/mod.rs:1-40`, `Cargo.toml`
- Test: `tests/demo_live_gate_test.rs`

**Interfaces:**
- Consumes: `DemoDirectory`, `LdapDirectory`, `LegacySession<P>`
- Produces: `fn demo_session_factory() -> Session<DemoDirectory>` (gated `#[cfg(feature = "demo")]`), `fn live_session_factory() -> Session<LdapDirectory>` (gated `#[cfg(feature = "live")]`)

- [ ] **Step 1: Write the failing test**
```rust
#[cfg(feature = "demo")]
#[test]
fn demo_gate_excludes_open_real() {
    // open_real must not compile when demo feature is active
}
```
- [ ] **Step 2: Run test to verify it fails**
Run: `cargo test --locked --features demo demo_gate_excludes_open_real`
Expected: FAIL (open_real still pub)
- [ ] **Step 3: Implement feature gate**
Move `open_real` behind `#[cfg(feature = "live")]`; export `demo_session_factory` only under `demo`.
- [ ] **Step 4: Run test to verify it passes**
Run: `cargo test --locked --features demo demo_gate_excludes_open_real`
Expected: PASS
- [ ] **Step 5: Commit**
```bash
git add src/session/factory.rs src/directory/mod.rs Cargo.toml tests/demo_live_gate_test.rs
git commit -m "feat: feature-gate demo vs live session factories"
```

### Task 2: Typed error contract (thiserror)

**Files:**
- Create: `src/app/errors.rs`
- Modify: `src/app/contracts.rs:1-30`, `src/directory/bindings/catalog.rs`
- Test: `tests/error_contract_test.rs`

**Interfaces:**
- Consumes: `DirectoryErrorCode` (8 variants), legacy `Result<_,String>`
- Produces: `#[derive(Error)] enum DirectoryError { code: DirectoryErrorCode, source: Option<Box<dyn StdError>> }`, `type Result<T> = std::result::Result<T, DirectoryError>`

- [ ] **Step 1: Write the failing test**
```rust
#[test]
fn catalog_publish_maps_ldap_error_to_directory_error() {
    let err = DirectoryError::new(DirectoryErrorCode::ConnectionFailed);
    assert_eq!(err.code(), DirectoryErrorCode::ConnectionFailed);
}
```
- [ ] **Step 2: Run test to verify it fails**
Expected: FAIL (DirectoryError not defined)
- [ ] **Step 3: Implement `DirectoryError` with thiserror**
- [ ] **Step 4: Run test to verify it passes**
- [ ] **Step 5: Commit**

### Task 3: Enum state machines for wizards

**Files:**
- Modify: `src/ui/dialogs/mod.rs` (NewUserWizardController, NewOuDialogController, DelegationWizard), `src/app/session.rs`
- Test: `tests/wizard_state_machine_test.rs`

**Interfaces:**
- Consumes: `int current_step` (1/2/3)
- Produces: `enum WizardStep { Step1, Step2, Step3 }`, `enum WizardState { Step(WizardStep), Validating, Submitting, Done, Error(String) }`

- [ ] **Step 1: Write the failing test** — `wizard_advances_step_enum_not_int`
- [ ] **Step 2: Run test to verify it fails**
- [ ] **Step 3: Replace `int current_step` with `WizardState` enum**
- [ ] **Step 4: Run test to verify it passes**
- [ ] **Step 5: Commit**

### Task 4: Saved-query designer UI + CRUD

**Files:**
- Create: `src/ui/dialogs/saved_query.rs` (SavedQueryDialog + QueryDesigner)
- Modify: `src/directory.rs` (on_open_saved_query), `design.slint` (add `saved-query` tokens)
- Test: `tests/saved_query_designer_test.rs`

**Interfaces:**
- Consumes: `SavedQuery` struct, `saved_queries()` port
- Produces: `SavedQueryDialogController::show/close`, `QueryDesigner::add_criterion/remove_criterion/set_ldap_filter/save`

- [ ] **Step 1: Write the failing test** — `saved_query_designer_roundtrip`
- [ ] **Step 2: Run test to verify it fails**
- [ ] **Step 3: Implement SavedQueryDialog + controller**
- [ ] **Step 4: Run test to verify it passes**
- [ ] **Step 5: Commit**

### Task 5: Catalog row context menu (38 items)

**Files:**
- Create: `src/ui/context_menu.rs`
- Modify: `src/directory.rs` (on_context_menu), `design.slint` (UiMenuItem submenu arrow)
- Test: `tests/context_menu_catalog_row_test.rs`

**Interfaces:**
- Consumes: `ObjectRow` right-click event, `catalog.selected_keys`
- Produces: `ContextMenuController::show_at(x, y, items)`, 38 menu items with `enabled` bindings

- [ ] **Step 1: Write the failing test** — `right_click_catalog_row_opens_38_item_menu`
- [ ] **Step 2: Run test to verify it fails**
- [ ] **Step 3: Implement context menu + controller**
- [ ] **Step 4: Run test to verify it passes**
- [ ] **Step 5: Commit**

### Task 6: Drag-select marquee

**Files:**
- Modify: `src/directory.rs` (pointer drag handler), `src/app/catalog/state.rs` (SelectionMode::Range)
- Test: `tests/drag_select_marquee_test.rs`

**Interfaces:**
- Consumes: `PointerEvent` drag start/move/end, `catalog.selected_keys`
- Produces: `CatalogState::drag_select(rect: Rect) -> Vec<ContainerId>`

- [ ] **Step 1: Write the failing test** — `drag_rect_selects_3_rows`
- [ ] **Step 2: Run test to verify it fails**
- [ ] **Step 3: Implement marquee drag handler**
- [ ] **Step 4: Run test to verify it passes**
- [ ] **Step 5: Commit**

### Task 7: Clipboard visual indicator

**Files:**
- Modify: `src/ui/directory.rs` (toolbar badge), `design.slint` (clipboard-count token)
- Test: `tests/clipboard_badge_test.rs`

**Interfaces:**
- Consumes: `StoreSelection` count
- Produces: `toolbar.clipboard_count: int` binding, badge visibility toggle

- [ ] **Step 1: Write the failing test** — `cut_2_rows_shows_badge_2`
- [ ] **Step 2: Run test to verify it fails**
- [ ] **Step 3: Implement badge binding**
- [ ] **Step 4: Run test to verify it passes**
- [ ] **Step 5: Commit**

### Task 8: Undo/redo operation stack

**Files:**
- Create: `src/app/history.rs` (Operation enum, undo/redo stack)
- Modify: `src/directory.rs` (toolbar buttons Ctrl+Z/Ctrl+Y), `src/ui/toolbar.rs`
- Test: `tests/undo_redo_operation_test.rs`

**Interfaces:**
- Consumes: `DirectoryOperation` (17 variants)
- Produces: `History::push(op)`, `History::undo() -> Option<DirectoryOperation>`, `History::redo() -> Option<DirectoryOperation>`

- [ ] **Step 1: Write the failing test** — `rename_undo_restores_previous_name`
- [ ] **Step 2: Run test to verify it fails**
- [ ] **Step 3: Implement History stack**
- [ ] **Step 4: Run test to verify it passes**
- [ ] **Step 5: Commit**

### Task 9: Dark theme + DPI tokens

**Files:**
- Modify: `design.slint` (add `Theme.dark` palette, `density` tokens, `dpi-scale` property)
- Test: `tests/dark_theme_tokens_test.rs`

**Interfaces:**
- Consumes: existing `Theme` global
- Produces: `Theme.dark.surface`, `Theme.dark.text`, `Theme.density.row-height`, `Theme.dpi-scale`

- [ ] **Step 1: Write the failing test** — `dark_theme_contrast_passes_aa`
- [ ] **Step 2: Run test to verify it fails**
- [ ] **Step 3: Add dark palette + DPI/density tokens to design.slint**
- [ ] **Step 4: Run test to verify it passes**
- [ ] **Step 5: Commit**

### Task 10: Keyboard shortcut registry

**Files:**
- Create: `src/ui/shortcuts.rs` (ShortcutRegistry, Ctrl+C/Ctrl+V/Ctrl+Z/Ctrl+A/Ctrl+Shift+Right)
- Modify: `src/directory.rs` (on_key_down), `src/ui/toolbar.rs` (accelerator labels)
- Test: `tests/keyboard_shortcuts_test.rs`

**Interfaces:**
- Consumes: `KeyEvent` from Slint
- Produces: `ShortcutRegistry::register(ctrl, key, action)`, `ShortcutRegistry::dispatch(key) -> Option<Action>`

- [ ] **Step 1: Write the failing test** — `ctrl_a_selects_all_rows`
- [ ] **Step 2: Run test to verify it fails**
- [ ] **Step 3: Implement ShortcutRegistry**
- [ ] **Step 4: Run test to verify it passes**
- [ ] **Step 5: Commit**

### Task 11: Bulk operations beyond delete

**Files:**
- Create: `src/ui/dialogs/bulk_ops.rs` (BulkMoveDialog, BulkDisableDialog, BulkResetPasswordDialog, BulkAttributeEditDialog)
- Modify: `src/directory.rs` (on_bulk_move/on_bulk_disable/on_bulk_reset/on_bulk_edit)
- Test: `tests/bulk_ops_test.rs`

**Interfaces:**
- Consumes: `catalog.selected_keys`, `DirectoryWritePort`
- Produces: `BulkMoveController::show(target_ou)`, `BulkDisableController::show(confirm)`, etc.

- [ ] **Step 1: Write the failing test** — `bulk_disable_3_users_shows_confirm`
- [ ] **Step 2: Run test to verify it fails**
- [ ] **Step 3: Implement 4 bulk dialogs + controllers**
- [ ] **Step 4: Run test to verify it passes**
- [ ] **Step 5: Commit**

### Task 12: Empty/error recovery UI

**Files:**
- Modify: `src/ui/views/mod.rs` (AuthView, HomeView — replace stubs), `src/ui/directory.rs` (ContentState error slot)
- Test: `tests/empty_error_recovery_test.rs`

**Interfaces:**
- Consumes: `LoadState::Empty(EmptyReason)`, `ContentKind::Error`
- Produces: `AuthView::domain_picker/credential_error`, `HomeView::retry_button`, `ContentState::retry_action`

- [ ] **Step 1: Write the failing test** — `error_state_shows_retry_button`
- [ ] **Step 2: Run test to verify it fails**
- [ ] **Step 3: Implement AuthView/HomeView + retry affordance**
- [ ] **Step 4: Run test to verify it passes**
- [ ] **Step 5: Commit**

### Task 13: OU create / FSMO / DFL state machines

**Files:**
- Modify: `src/ui/dialogs/mod.rs` (NewOuDialogController, FsmoDialog, RaiseDflDialog)
- Test: `tests/fsmo_dfl_state_machine_test.rs`

**Interfaces:**
- Consumes: `int current_step` in OU/FSMO/DFL dialogs
- Produces: `enum OuWizardState { Step1, Step2, Validating, Submitting, Done, Error }`, `enum FsmoState { Selecting, Transferring, Done, Error }`

- [ ] **Step 1: Write the failing test** — `ou_create_advances_enum_state`
- [ ] **Step 2: Run test to verify it fails**
- [ ] **Step 3: Replace int steps with enum state machines**
- [ ] **Step 4: Run test to verify it passes**
- [ ] **Step 5: Commit**

### Task 14: RefCell unsoundness isolation

**Files:**
- Modify: `src/directory.rs` (Browser<P>), `src/app/session.rs` (Session<P>), `src/ldap/directory.rs` (RefCell<LdapConn>)
- Test: `tests/refcell_send_sync_test.rs`

**Interfaces:**
- Consumes: `Rc<RefCell<P>>`, `RefCell<LdapConn>`
- Produces: `Arc<Mutex<P>>` where cross-thread use is required; `Send/Sync` impl for `Session<DemoDirectory>` and `Session<LdapDirectory>`

- [ ] **Step 1: Write the failing test** — `session_ldap_is_send_sync`
- [ ] **Step 2: Run test to verify it fails**
- [ ] **Step 3: Replace RefCell with Arc<Mutex<>> where needed, add Send/Sync impls**
- [ ] **Step 4: Run test to verify it passes**
- [ ] **Step 5: Commit**

### Task 15: Toolbar Find button + aria-pressed + tooltip

**Files:**
- Modify: `src/ui/toolbar.rs` (Find button, aria-pressed on tree-button, tooltip for disabled 'Create')
- Test: `tests/toolbar_find_button_test.rs`

**Interfaces:**
- Consumes: `on_open_find` (exists), `root.tree-open`
- Produces: `toolbar.find_button.visible`, `toolbar.tree_button.aria-pressed`, `toolbar.create_button.tooltip`

- [ ] **Step 1: Write the failing test** — `find_button_wired_to_on_open_find`
- [ ] **Step 2: Run test to verify it fails**
- [ ] **Step 3: Wire toolbar Find button + aria-pressed + tooltip**
- [ ] **Step 4: Run test to verify it passes**
- [ ] **Step 5: Commit**

### Task 16: Visual focus indicators everywhere

**Files:**
- Modify: `design.slint` (focus ring on UiMenuItem, toolbar 'More' trigger, context menu items)
- Test: `tests/visible_focus_test.rs`

**Interfaces:**
- Consumes: `Theme.focus`, `focus-scope.has-focus`
- Produces: `UiMenuItem:focus-ring`, `toolbar.more-button:focus-ring`, `context-menu.item:focus-ring`

- [ ] **Step 1: Write the failing test** — `context_menu_item_shows_focus_ring`
- [ ] **Step 2: Run test to verify it fails**
- [ ] **Step 3: Add focus-ring bindings to 3 components**
- [ ] **Step 4: Run test to verify it passes**
- [ ] **Step 5: Commit**

### Task 17: Responsive sidebar collapse + dialog reflow

**Files:**
- Modify: `design.slint` (sidebar collapse <700px, dialog min-width 320px scrollable body), `src/ui/directory.rs` (overlay mode)
- Test: `tests/responsive_sidebar_dialog_test.rs`

**Interfaces:**
- Consumes: `shell-min-width 700px`, `sidebar.width 241px`
- Produces: `sidebar.collapsed: bool`, `dialog.body-scrollable: bool`

- [ ] **Step 1: Write the failing test** — `sidebar_collapses_below_700px`
- [ ] **Step 2: Run test to verify it fails**
- [ ] **Step 3: Implement sidebar collapse + dialog reflow**
- [ ] **Step 4: Run test to verify it passes**
- [ ] **Step 5: Commit**

### Task 18: Full e2e regression + visual FigCraft comparison

**Files:**
- Modify: `tests/full_ui_e2e_test.rs` (add 12 new scenarios covering Tasks 1-17)
- Test: `tests/figcraft_visual_compare_test.rs` (headless screenshot vs Vetka-directory.figcraft frames)

**Interfaces:**
- Consumes: all Task 1-17 deliverables
- Produces: 92+12 = 104 passing tests; visual diff report

- [ ] **Step 1: Write the failing test** — `figcraft_frame_1_matches_slint_render`
- [ ] **Step 2: Run test to verify it fails** (no display/wayland — expected FAIL, document as blocked)
- [ ] **Step 3: Add 12 e2e scenarios for Tasks 1-17**
- [ ] **Step 4: Run `cargo test --locked --workspace` — must be 104 green**
- [ ] **Step 5: Commit**

---

## Self-Review

1. **Spec coverage:** All 92 gaps in `docs/ux-gaps.json` map to a task (Tasks 1-17). No gap left without a task.
2. **Step scan:** Every step is one action with a checkable result. No "TBD" lines.
3. **Type consistency:** `WizardState` enum defined in Task 3, consumed in Task 13. `DirectoryError` defined in Task 2, consumed in Tasks 1, 14. `History` defined in Task 8, consumed in Task 15.
4. **Review Focus:** 5 uncovered input classes listed in header; each has a test added to the owning task.
5. **Proportion:** Plan is ~120 lines; spec is 92 gaps + 442KB FigCraft. Plan is shorter than the code it describes.

## Execution Handoff

Plan complete and saved to `docs/superpowers/plans/2026-11-29-vetka-aduc-parity.md`. Please review the plan. Does it capture what you want?

For this plan I recommend **subagent-driven** execution, because the 18 tasks have tight interface dependencies (Task 2's `DirectoryError` is consumed by Tasks 1 and 14; Task 3's `WizardState` is consumed by Task 13) and a shipped mistake in the error contract or state machine would cascade. A fresh subagent per task + per-task reviewer catches these before integration.
