# Full ADUC Interface Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:dispatching-parallel-agents and superpowers:subagent-driven-development / executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build the complete, multi-window graphical user interface for Vetka (Active Directory Users and Computers replacement) running on an in-memory synthetic directory before network protocol integration.

**Architecture:** The UI is partitioned into 4 decoupled domains: Domain 1 (Data Engine & Schema State in `src/directory/`), Domain 2 (Native Properties Windows in `ui/properties/` and `src/ui/properties/`), Domain 3 (Wizards & Action Dialogs in `ui/dialogs/` and `src/ui/dialogs/`), and Domain 4 (Main Console Shell, Menus, Toolbar, Tree, and Window Manager in `ui/` and `src/ui/`). Secondary windows run as native Slint `Window` instances managed by a central window coordinator.

**Tech Stack:** Rust (Edition 2024), Slint 1.19.0 (Winit backend, software/cross-platform renderer), Serde.

**Spec:** [`docs/superpowers/specs/2026-11-20-full-ui-design.md`](file:///home/fakelog/Проекты/Vetka/docs/superpowers/specs/2026-11-20-full-ui-design.md)

---

## Global Constraints

- Must compile cleanly with `cargo check` and `cargo test --workspace` on Rust Edition 2024 with zero warnings.
- Slint components must adhere to version 1.19.0 syntax.
- Multilingual and Unicode support: full Cyrillic support in all strings, filters, names, and logs.
- Independent windows for Properties, Find, and Wizards; in-window modal layers for nested confirmation/picker popups.
- All mock state modifications must be non-destructive until "Apply" or "OK" is pressed.

## Review Focus

1. **Accidental Deletion:** Attempting to delete a protected OU or container must be prevented with a clear warning dialog unless protection is explicitly toggled off.
2. **Password Policy / Reset:** Password reset must support both setting a new password and toggling "User must change password at next logon" and "Unlock account".
3. **Draft Isolation:** Opening properties for an object, editing fields, and clicking "Cancel" must leave the original object unmodified.
4. **Multi-Selection Actions:** Selecting multiple items in the workspace table and triggering bulk move/delete or multi-user properties must update all selected items without partial corruption.
5. **FSMO Role Transfer:** Changing the RID Master, PDC Emulator, or Infrastructure Master role must transfer the role between `DC1` and `DC2` and immediately reflect on the FSMO dialog and domain properties.

---

## Task Breakdown & Dependency Graph

```mermaid
graph TD
    T1[Task 1: Domain 1 - Data Engine, Schema & In-Memory State] --> T2[Task 2: Domain 2 - Object Properties Windows]
    T1 --> T3[Task 3: Domain 3 - Wizards, Actions & Find Dialogs]
    T1 --> T4[Task 4: Domain 4 - Console Shell, Menu Bar, Tree & Window Manager]
    T2 --> T5[Task 5: End-to-End Integration, Multi-Window Coordination & Verification]
    T3 --> T5
    T4 --> T5
```

Tasks 2, 3, and 4 depend on Task 1's interfaces, but can be worked on concurrently using `dispatching-parallel-agents` once Task 1 is complete!

---

### Task 1: Domain 1 — Data Engine, Schema, Attributes & In-Memory State

**Files:**
- Modify: `src/directory/mod.rs`
- Modify: `src/directory/demo.rs`
- Create: `src/directory/attributes.rs`
- Create: `src/directory/security.rs`
- Create: `src/directory/query.rs`
- Test: `tests/directory_engine_test.rs`

**Interfaces:**
- Produces:
  - `pub struct AdAttributes` (all typed standard AD attributes: `sam_account_name`, `user_principal_name`, `display_name`, `mail`, `title`, `department`, `company`, `manager`, `member_of`, `logon_hours`, `user_account_control`, `account_expires`, `pwd_last_set`, `profile_path`, `script_path`, `home_directory`, `home_drive`, `telephone_number`, `mobile`, `office`, `street_address`, `city`, `state`, `postal_code`, `country`, `os_name`, `os_version`, `laps_password`, `bitlocker_recovery_key`, `custom_attributes: HashMap<String, AttributeValue>`).
  - `pub enum AttributeValue { String(String), Int(i64), Bool(bool), DateTime(String), Binary(Vec<u8>), MultiString(Vec<String>), Dn(String) }`
  - `pub struct SecurityDescriptor { pub owner: String, pub dacl: Vec<Ace>, pub sacl: Vec<Ace> }`
  - `pub struct Ace { pub trustee: String, pub access_mask: u32, pub ace_type: AceType, pub inherited: bool }`
  - `pub struct FsmoRoles { pub rid_master: String, pub pdc_emulator: String, pub infrastructure_master: String }`
  - `pub struct DomainInfo { pub domain_name: String, pub netbios_name: String, pub dfl: String, pub domain_controllers: Vec<String>, pub active_dc: String, pub fsmo: FsmoRoles }`
  - Extended `DirectoryReader` and `DirectoryEditor` traits with CRUD, search, password reset, unlock, enable/disable, move, rename, delete, FSMO transfer, and effective access calculation.

- [ ] **Step 1: Write integration tests for `DemoDirectory` engine**
  Create `tests/directory_engine_test.rs` covering:
  - Object creation (User, Group, OU, Computer).
  - Property updates with typed attributes and custom attributes.
  - Password reset with unlock flag and account control flag changes.
  - Accidental deletion protection check.
  - LDAP basic query evaluation (`(sAMAccountName=ivan*)`, `(&(objectClass=user)(department=ИТ*))`).
  - FSMO role transfer between `DC1` and `DC2`.

- [ ] **Step 2: Run test to verify it fails**
  Run: `cargo test --test directory_engine_test`
  Expected: FAIL (modules and methods not yet defined).

- [ ] **Step 3: Implement data structures in `src/directory/attributes.rs`, `security.rs`, `query.rs`**
  Implement typed attributes, security descriptor, ACE structures, and LDAP filter matcher.

- [ ] **Step 4: Update `src/directory/mod.rs` and `src/directory/demo.rs`**
  Populate comprehensive demo data with 30+ objects across standard containers (*Builtin, Computers, Domain Controllers, ForeignSecurityPrincipals, Managed Service Accounts, System, Users*, and departmental OUs).
  Implement all methods in `DemoDirectory`.

- [ ] **Step 5: Run tests to verify they pass**
  Run: `cargo test --test directory_engine_test`
  Expected: PASS.

---

### Task 2: Domain 2 — Object Properties Windows & Attribute/Security Editors

**Files:**
- Create: `ui/properties/user_properties.slint`
- Create: `ui/properties/group_properties.slint`
- Create: `ui/properties/computer_properties.slint`
- Create: `ui/properties/ou_properties.slint`
- Create: `ui/properties/resource_properties.slint`
- Create: `ui/properties/multi_properties.slint`
- Create: `ui/properties/attribute_editor.slint`
- Create: `ui/properties/security_tab.slint`
- Create: `src/ui/properties/mod.rs`
- Create: `src/ui/properties/user.rs`
- Create: `src/ui/properties/group.rs`
- Create: `src/ui/properties/computer.rs`
- Create: `src/ui/properties/ou.rs`

**Interfaces:**
- Consumes: `AdAttributes`, `Entry`, `DemoDirectory` from Task 1.
- Produces:
  - Slint components: `UserPropertiesWindow`, `GroupPropertiesWindow`, `ComputerPropertiesWindow`, `OuPropertiesWindow`, `MultiUserPropertiesWindow`.
  - Rust controller methods:
    `pub fn show_user_properties(entry: &Entry, directory: Rc<RefCell<DemoDirectory>>, on_save: impl Fn()) -> UserPropertiesWindow`
    `pub fn show_group_properties(...)`
    `pub fn show_computer_properties(...)`
    `pub fn show_ou_properties(...)`

- [ ] **Step 1: Write property sheet Slint components**
  - Implement `user_properties.slint` with tab widget: General, Address, Telephones, Organization, Account (with logon hours grid & account flags), Profile, Member Of, Object, Security, Attribute Editor.
  - Implement `group_properties.slint`: General, Members, Member Of, Managed By, Object, Security, Attribute Editor.
  - Implement `computer_properties.slint`: General, Operating System, Member Of, Location, Managed By, LAPS, BitLocker, Object, Security, Attribute Editor.
  - Implement `ou_properties.slint`, `resource_properties.slint`, `multi_properties.slint`.
  - Implement shared tabs `attribute_editor.slint` (with filtering and syntax-aware value editing) and `security_tab.slint` (DACL, SACL, Effective Access tab).

- [ ] **Step 2: Implement Rust controllers in `src/ui/properties/`**
  - Create working draft snapshot (`DraftCopy`) on window open.
  - Wire up "Apply", "OK", and "Cancel" callbacks.
  - Wire up "Add/Remove Member" and "Set Primary Group" callbacks.
  - Wire up Attribute Editor add/edit/clear callbacks.

- [ ] **Step 3: Verification with test harness**
  Verify properties windows compile cleanly and map fields bidirectionally with unit tests.
  Run: `cargo check`

---

### Task 3: Domain 3 — Creation Wizards, Action Dialogs & Search / Picker

**Files:**
- Create: `ui/dialogs/new_user_wizard.slint`
- Create: `ui/dialogs/new_group_dialog.slint`
- Create: `ui/dialogs/new_ou_dialog.slint`
- Create: `ui/dialogs/new_computer_dialog.slint`
- Create: `ui/dialogs/reset_password_dialog.slint`
- Create: `ui/dialogs/move_dialog.slint`
- Create: `ui/dialogs/rename_dialog.slint`
- Create: `ui/dialogs/delete_confirm_dialog.slint`
- Create: `ui/dialogs/find_window.slint`
- Create: `ui/dialogs/object_picker_dialog.slint`
- Create: `ui/dialogs/delegation_wizard.slint`
- Create: `ui/dialogs/fsmo_dialog.slint`
- Create: `ui/dialogs/raise_dfl_dialog.slint`
- Create: `src/ui/dialogs/mod.rs`
- Create: `src/ui/dialogs/wizards.rs`
- Create: `src/ui/dialogs/find.rs`
- Create: `src/ui/dialogs/actions.rs`

**Interfaces:**
- Consumes: `DemoDirectory`, `Entry`, `ObjectKind` from Task 1.
- Produces:
  - Slint components: `NewUserWizard`, `NewGroupDialog`, `NewOuDialog`, `ResetPasswordDialog`, `MoveDialog`, `RenameDialog`, `DeleteConfirmDialog`, `FindWindow`, `ObjectPickerDialog`, `DelegationWizard`, `FsmoDialog`, `RaiseDflDialog`.
  - Rust controller functions to spawn and handle each wizard/dialog with callbacks.

- [ ] **Step 1: Write creation wizards and action dialogs in `ui/dialogs/`**
  - `new_user_wizard.slint`: 3-step wizard (Names/Logon -> Password/Options -> Summary).
  - `new_group_dialog.slint`: Group name, pre-2000 name, Scope, Type.
  - `new_ou_dialog.slint`: Name, Protect from accidental deletion.
  - `reset_password_dialog.slint`: New password, confirm, must change password checkbox, unlock checkbox.
  - `move_dialog.slint`: Container tree picker.
  - `find_window.slint`: Standalone search window with Find dropdown, In scope picker, tabs (Standard, Advanced LDAP), results table.
  - `object_picker_dialog.slint`: Multi-select principal picker with Check Names resolution.
  - `delegation_wizard.slint`: Multi-step Delegation of Control wizard.
  - `fsmo_dialog.slint`: Operations masters (RID, PDC, Infrastructure) with change buttons.
  - `raise_dfl_dialog.slint`: Domain functional level upgrade.

- [ ] **Step 2: Implement Rust controllers in `src/ui/dialogs/`**
  - Bind inputs and submit actions to `DemoDirectory`.
  - Handle validation errors (empty names, password mismatch, accidental deletion alert).

- [ ] **Step 3: Verification**
  Run: `cargo check`

---

### Task 4: Domain 4 — Main Console Shell, Menus, Toolbar, Tree & Window Manager

**Files:**
- Create: `ui/components/menu_bar.slint`
- Create: `ui/components/toolbar.slint`
- Create: `ui/components/context_menu.slint`
- Modify: `ui/components/directory_sidebar.slint`
- Modify: `ui/views/directory_workspace.slint`
- Modify: `ui/views/home_view.slint`
- Modify: `ui/main_window.slint`
- Create: `src/ui/window_manager.rs`
- Modify: `src/ui/directory.rs`
- Modify: `src/ui/mod.rs`

**Interfaces:**
- Consumes: Components from Tasks 2 & 3, `DemoDirectory` from Task 1.
- Produces:
  - `WindowManager` tracking open native windows by object key/type.
  - Full main window with top menu bar (*Файл, Действие, Вид, Справка*), action toolbar, container tree with Advanced Features toggle, context menus, and multi-selection table.

- [ ] **Step 1: Implement `WindowManager` in `src/ui/window_manager.rs`**
  - Track open windows in a hashmap keyed by object ID/dialog type.
  - Focus existing window if already open; spawn new window if not.
  - Broadcast data refresh events to all open windows and the main table when an object is modified.

- [ ] **Step 2: Implement Menu Bar and Toolbar in `ui/components/`**
  - `menu_bar.slint`: File, Action, View (with Advanced Features toggle), Help.
  - `toolbar.slint`: Up, Cut, Copy, Paste, Delete, Properties, Find, Filter, Advanced Features, Refresh.

- [ ] **Step 3: Update `directory_sidebar.slint` and `directory_workspace.slint`**
  - Show full AD container hierarchy: Builtin, Computers, Domain Controllers, ForeignSecurityPrincipals, Managed Service Accounts, System, Users, LostAndFound, Saved Queries.
  - Filter visibility of System and LostAndFound based on `advanced_features` flag.
  - Add right-click context menu to table rows and background.
  - Support multi-selection in table.

- [ ] **Step 4: Wire up callbacks in `src/ui/directory.rs` and `src/ui/mod.rs`**
  - Connect all menu actions, toolbar buttons, and context menu items to `WindowManager`.

- [ ] **Step 5: Verification**
  Run: `cargo check`

---

### Task 5: End-to-End Integration, Multi-Window Coordination & Verification

**Files:**
- Create: `tests/full_ui_e2e_test.rs`
- Modify: `src/main.rs`
- Modify: `README.md`

**Interfaces:**
- Validates the entire integrated application.

- [ ] **Step 1: Write automated end-to-end integration tests**
  Create `tests/full_ui_e2e_test.rs` to verify:
  - Initializing `MainWindow` and `DemoDirectory`.
  - Navigating through all standard containers in the tree.
  - Advanced Features toggle toggling visibility of System and LostAndFound.
  - Creating a user, group, and OU through controllers and verifying appearance in directory.
  - Updating user properties (General, Account flags, Organization) and verifying `is_dirty` and Apply logic.
  - FSMO role transfer and DFL elevation.
  - Accidental deletion protection rejection and override.

- [ ] **Step 2: Run all tests**
  Run: `cargo test --workspace`
  Expected: All tests PASS with zero errors.

- [ ] **Step 3: Build release binary and verify startup**
  Run: `cargo build`
  Verify no compiler warnings or Slint compilation errors.

- [ ] **Step 4: Update Documentation**
  Update `README.md` reflecting the complete UI coverage, available demo windows, and test instructions.
