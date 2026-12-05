# Vetka Directory UX Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development. Complete the two foundation stages in order, then execute the feature lanes in parallel. Steps use checkbox syntax.

**Goal.** Transfer the Vetka console to typed scripts, update the working screens and save the RMB route → “Properties” → a separate window.

**Architecture.** Modular monolith with one session owner, outgoing ports and projections for Slint. The transition bridge serves existing entry points and provides both parties with one demo provider instance per session.

**Stack.** Rust 1.100, Edition 2024, Slint and slint-build 1.19.0, Winit, software renderer, accessibility.

**Specification.** [2026-11-27-directory-ux-design.md](../specs/2026-11-27-directory-ux-design.md)

## General restrictions

- Preserve public Slint callbacks, public Rust exports and semantics of existing operations, except for approved interface changes and mandatory mass deletion confirmation.
- The layers and direction of imports are defined in the specification. Connecting network, background production-I/O, persistent storage, fixing bulk transfer and identifying bulk property windows are not included in this plan.
- Steps 1 and 2 do not change the screen files. The first transfer affecting the screen will be the stage 3 task after passing both gates.
- In updated UI files, color, padding, typography and dimensions are taken from the foundation. Text pairs ≥ 4.5:1, significant borders and focus indicators ≥ 3:1, padding 4 px. Metrics, palette values ​​and texts according to the approved specification.
- The main window is checked at 1240x780, 900x600 and 700x490, dialogs at their minimums. 125% and 150% verification is performed on available platforms that support scaling. The visual hierarchy is checked by the developer using the layouts.
- For an atomic commit, take only task files. If there is no git metadata, save the changes in the working folder and explicitly indicate that committing is not available.
- The Cargo command filters below refer to the names of the new tests. Red check - regression or missing contract, green - the expected tests were found and passed. An error in obtaining a dependency or running with zero tests is not considered a result.

## Review priorities

| Risk | Check |
| --- | --- |
| Background response from previous session or request overwrites list | 1.3 — `session_completion_rejects_stale` |
| Old form writes to a separate demo directory or updates only the old view | 1.5 — `bridge_refreshes_both_paths_once` |
| After changing the allocation, the confirmation deletes other objects, reruns, or deletes the subtree | 3.O1 - `bulk_delete_uses_pinned_ids_once`, `bulk_delete_preserves_guards`; 3.I - real inputs |
| After narrowing the window, the active filter is hidden and the output appears as an empty container | 3.C2 — `catalog_filter_visible_at_min_size` |
| Properties window closes when write fails or loses draft when updating catalog | 3.P1 — `properties_failed_save_preserves_draft` |

## File Ownership

| Owner | Files and responsibility |
| --- | --- |
| Integrator | `src/lib.rs`, `src/bootstrap.rs`, `src/domain/**`, `src/directory/mod.rs`, `src/infra/**`, `src/app/{mod,contracts,ports,session,routing}.rs`, `src/ui/mod.rs`, `src/ui/directory.rs`, `src/ui/window_manager.rs`, general `src/ui/bindings/mod.rs` and `tests/full_ui_e2e_test.rs`. One owner transfers or deletes legacy bindings after connecting features |
| UI foundation | `ui/components/{design,primitives,window_frame,content_state}.slint`, `tests/ui_foundation_test.rs`, `tests/fixtures/ui_foundation.slint` |
| C - shell and directory | `src/app/catalog/**`, `src/ui/bindings/catalog.rs`, `ui/main_window.slint`, `ui/views/**`, `ui/components/{directory_sidebar,menu_bar,toolbar,context_menu,workspace_controls,workspace_table,shell_action,session_map}.slint`. If necessary, new catalog components in `ui/components/catalog/**` |
| P - properties | `src/app/properties/**`, `src/ui/bindings/properties.rs`, `src/ui/properties/**`, `ui/properties/**` |
| S - search and selection | `src/app/search/**`, `src/ui/bindings/search.rs`, `src/ui/dialogs/find.rs`, `ui/dialogs/{find_window,object_picker_dialog}.slint` |
| O - operations | `src/app/operations/**`, `src/ui/bindings/operations.rs`, `src/ui/dialogs/{actions,wizards}.rs`, other `ui/dialogs/*.slint`, including the new `bulk_delete_dialog.slint` |

The integrator owns the general `src/ui/dialogs/mod.rs` export, adapter registration and inter-feature contract changes. Adapters use registered commands and targets, without directly creating windows of neighboring features. In stage 3, the C/P/S/O tracks are parallel; Within a track, tasks are executed in the order specified. Lanes use consistent signatures and independent fixtures. Integration follows a local review of each track.

## Stage 1 - architectural frame

### 1.1. Separate the domain and demo provider from the public façade

**Files.** Create `src/domain/{mod,attributes,security,query}.rs`, `src/infra/{mod,demo/mod}.rs`. Change `src/{lib.rs,directory/mod.rs}`. Transfer the contents of the corresponding files from `src/directory/`.

**Contract.** `domain::{ObjectId, ObjectKind, Entry, AdAttributes, DomainInfo}` - single types. `vetka::directory::{DirectoryReader, DirectoryEditor, DemoDirectory, Entry, ObjectId, ObjectKind}` retains the same type signatures and identity.

- [ ] Validation of `domain_legacy_facade_round_trip` in `tests/directory_engine_test.rs`: assignment of domain type to compatible type via available test input and existing demo object creation/lookup returns the same ID. If the domain module is closed for integration tests, place the identity check in the `src/domain/mod.rs` unit test, and leave the scripts in the existing test.
- [ ] `cargo test --locked -p vetka domain_legacy_facade_round_trip` before editing records the absence of a new route.
- [ ] Transfer types, LDAP calculation and pure rules; leave the demo data and mutations in the infrastructure. Public localization methods in the facade are saved for old callers; the new UI localizes types itself.
- [ ] `cargo test --locked -p vetka domain_legacy_facade_round_trip` and `cargo test --locked --test directory_engine_test` pass.
- [ ] Commit `refactor: separate directory domain and demo adapter`.

### 1.2. Type outgoing ports and states

**Files.** Create `src/app/{mod,contracts,ports}.rs`; change `src/lib.rs`, `src/infra/demo/mod.rs`.

**Contract.** `DirectoryReadPort::{children(&self, ContainerId) -> Result<Vec<Entry>, DirectoryError>, lookup(&self, ObjectId) -> Result<Option<Entry>, DirectoryError>, find(&self, SearchSpec) -> Result<Vec<Entry>, DirectoryError>}`; `DirectoryWritePort::{update(&mut self, ObjectId, EntryPatch) -> Result<(), DirectoryError>, delete(&mut self, ObjectId, DeleteMode) -> Result<(), DirectoryError>}`. Domain IDs and enumerations are available through the application contract. The remaining reads and writes used are added using typed methods in the same port, checking signatures with public `DirectoryReader` and `DirectoryEditor` and preserving their façade. `DeleteMode::{ObjectOnly, ExplicitSubtree}`. In `EntryPatch`, no value means "no change", an explicit empty value clears the field. `LoadState<T>`, `EmptyReason`, `SubmitState`, `DirectoryError`, `AppError`, `Recovery`, `SessionId` and `RequestId` specification.

- [ ] Tests `ports_outcomes_`: `Ok(vec![])` for empty container, `Ok(None)` for missing object, `Err(ProtectedObject)` for protected deletion. An obviously empty description is cleared; a missing patch leaves the same. The compatible API retains the old security error message.
- [ ] `cargo test --locked -p vetka --lib ports_outcomes_` captures missing types or mismatch.
- [ ] Implement ports through general demo operations. Errors are classified where they occur. Save the search algorithm, security rules, and public façade behavior.
- [ ] `cargo test --locked -p vetka --lib ports_outcomes_` and `cargo test --locked --test directory_engine_test` pass.
- [ ] Commit `feat: define typed directory ports and results`.

### 1.3. Enter the session owner and test end-to-end route

**Files.** Create `src/app/session.rs`, `src/infra/execution.rs`; change `src/app/{mod,contracts}.rs`, `src/infra/mod.rs`.

**Contract.** `SessionState` single-handedly changes the application state. `Session::dispatch(&mut self, command: AppCommand) -> AppUpdate`, `Session::complete(&mut self, completion: Completion) -> AppUpdate`. `AppUpdate` contains only changed projections and one-time effects. `AppCommand` routes feature commands. `Completion` carries session and request identifiers and a typed result. A quick demo executes the request synchronously across a port. For a test route, start with `CatalogCommand::Refresh` and `PropertiesCommand::Apply { window, changes }`.

- [ ] Tests `session_`: `session_completion_rejects_stale` feeds the results of the old query in the same session and the old session and checks that the new snapshot is unchanged. `session_applies_description_through_demo_port` reads the object, saves the description and checks the new projection without losing the filter. Add write failure via dummy port.
- [ ] `cargo test --locked -p vetka --lib session_` records the absence of a working route.
- [ ] Implement transitions, dispatching, filtering out-of-date results, and publishing changes. The editor is called once per received command. Do not connect the background client to the working application.
- [ ] `cargo test --locked -p vetka --lib session_` passes.
- [ ] Commit `feat: coordinate directory state and updates in one session`.

### 1.4. Fix the window contract and return the result

**Files.** Create `src/app/routing.rs`; change `src/app/{mod,contracts,session}.rs`.

**Contract.** `WindowRequest { origin: WindowId, target: WindowTarget }`, `WindowResult::{ObjectsSelected { origin: WindowId, ids: Vec<ObjectId> }, Cancelled { origin: WindowId }}`. The session matches the request and result with `SessionId` and `RequestId`. `WindowTarget` distinguishes between single/mass properties, object operations, search box and object selection. For transaction confirmations, the target allows the request ID to be passed; the set of objects belongs to `app/operations`.

- [ ] Tests `window_route_`: open properties from the search with the ID of the selected record; return the selection of objects to the initiator; canceling does not change the fields; replays, closed originator, and other session are ignored.
- [ ] `cargo test --locked -p vetka --lib window_route_` indicates no route.
- [ ] Implement session routing. One-time open/close effects are returned via `AppUpdate`. Targets do not contain Slint descriptors.
- [ ] `cargo test --locked -p vetka --lib window_route_` passes.
- [ ] Commit `feat: route window requests and results by session`.

### 1.5. Assemble the transition bridge and close gate 1

**Files.** Create `src/bootstrap.rs`, `src/infra/demo/compat.rs`, `tests/architecture_boundaries_test.rs`; change `src/{lib,main}.rs`, `src/ui/{mod,directory}.rs`, `src/app/{mod,contracts,session,routing}.rs`. Slint screens remain the same.

**Contract.** The assembly point owns the creation of one demo provider per session. The Compat adapter retains old calls and shares an instance with ports. After a successful write, one invalidation after releasing the borrowing updates both sides. `vetka::ui::run()` remains a compatible entry point.

- [ ] Add `bridge_refreshes_both_paths_once`: check old entry → new snapshot and new entry → old update, one provider call and one change notification. After changing the session, make sure that the old adapter does not update the new directory. In `architecture_boundaries_test`, check prohibitions on imports from the spec, with an explicit list of temporary legacy calls.
- [ ] Run `cargo test --locked -p vetka bridge_` and `cargo test --locked --test architecture_boundaries_test`. Before connecting the bridge, tests detect the absence of a path.
- [ ] Link facade, ports and session. Deliver notifications after recording and after borrowing is released. Before stage 3, register the forms `CatalogCommand`, `PropertiesCommand`, `SearchCommand`, `OperationsCommand` and snapshots listed in the track tasks, as well as registering their handlers in the dispatcher. At the first stage, cover only end-to-end route 1.3 and window protocol 1.4 with executable test. The remaining entry points work through the current bridge until a track connects them. Changes to general types after the gate are agreed upon by the integrator.
- [ ] Repeat both tests, then perform Gate 1 procedure below.
- [ ] Commit `refactor: wire one directory provider per session` and commit the results of gate 1 for the same revision.

## Stage 2 - tokens and basic UI primitives

### 2.1. Combine the topic into one source

**Files.** Edit `ui/components/design.slint`; create `tests/ui_foundation_test.rs`, `tests/fixtures/ui_foundation.slint`.

**Contract.** Save `Theme`, `Glyph`, `StatusBadge` for old calls. Export semantic colors, four typographic roles and metrics `space-1`...`space-6`, `space-8`, `space-10` for 4/8/12/16/20/24/32/40 px. The theme defines the roles of all components and the 880/1080 px and 560 px breakpoints of the available list width.

- [ ] Tests `theme_`: check scales from the specification, calculate the contrast of actual exported pairs through the fixture. Check text ≥ 4.5 for all assigned backgrounds, borders/focus ≥ 3.0. Fix the selected, disabled and pressed states.
- [ ] `cargo test --locked --test ui_foundation_test theme_` fixes the missing tokens before editing.
- [ ] Add tokens from the categories “Design tokens and basic components” and “Layout and resize”. Link the old theme names to the values, preserving the existing exported properties and the appearance of the current screens before the move.
- [ ] `cargo test --locked --test ui_foundation_test theme_` passes.
- [ ] Commit `feat: define semantic Slint theme tokens`.

### 2.2. Implement input and action primitives

**Files.** Create `ui/components/primitives.slint`; complete both fixtures of stage 2.

**Contract.** `UiButton { label, variant, enabled, activated() }`, `UiField { label, value, error-text, edited(string), accepted() }`, `UiFilter { current, options, changed(int) }`. `UiButton` supports primary, secondary, dangerous and icon actions. Custom activation for mouse, keyboard and accessibility issues one callback; updating the field projection does not cause it.

- [ ] Tests `controls_`: disabled blocks activation, each supported activation calls the command once; writing to `value` by the adapter does not simulate user input. The fixture compiles all options.
- [ ] `cargo test --locked --test ui_foundation_test controls_` shows the absence of primitives.
- [ ] Implement Slint primitives with visible focus, accessible names and states from the theme. Use standard widgets where they allow you to comply with roles and metrics.
- [ ] `cargo test --locked --test ui_foundation_test controls_` passes; visually check hover/pressed/focus/disabled when fixture launch is available.
- [ ] Commit `feat: add accessible tokenized Slint controls`.

### 2.3. Implement the composition of window, list and states

**Files.** Create `ui/components/{window_frame,content_state}.slint`; add `ui/components/primitives.slint` and stage 2 fittings.

**Contract.** `WindowFrame` accepts header and body and action slots; `ContentState { state, title, detail, action-label, action() }`. `UiRow`, `UiColumnHeader` and `UiMenuItem` receive text, selection/direction, enabled and callback activations. The adapter encodes the application state into a Slint enumeration. Idle, Loading, Empty, Error and Ready are different; the finished data belongs to the screen.

- [ ] Tests `composition_`: with minimal dimensions the body scrolls, buttons are accessible; Empty and Error display the given text and action; Loading does not cause a resend; row selection and sorting get available labels.
- [ ] `cargo test --locked --test ui_foundation_test composition_` records the absence of compositional elements.
- [ ] Implement components through layouts, `ScrollView`, available actions and tokens. Screens don't import them until gate 2.
- [ ] Repeat `cargo test --locked --test ui_foundation_test`, then perform Gate 2 procedure.
- [ ] Commit `feat: add reusable Slint window and content states` and commit the results of gate 2 for the same revision.

## Stage 3 - parallel feature transfer

### 3.C1. Transfer Directory Context, Selection and Commands

**Files.** Create `src/app/catalog/{mod,state}.rs`, `src/ui/bindings/catalog.rs`; the coordinator connects them in exports.

**Contract.** `CatalogCommand` includes `Browse(ObjectId)`, `Select { id, mode: SelectionMode }`, `ClearSelection`, `Search(String)`, `Filter(KindFilter)`, `Sort(SortKey)`, `Refresh` and `RequestDeleteSelection`. `CatalogSnapshot` provides Container, Path, Tree, Rows, Selected ID, Query, Filter, Sort and `LoadState`. The deletion is requested from application routing. Feature C does not implement confirmation or provider record.

- [ ] Tests `catalog_state_`: Ctrl/Shift retain the current semantics; container transition and request cleanup work as before; zero lines differentiates between container, query, and active filter; select does not publish the properties open command.
- [ ] `cargo test --locked -p vetka --lib catalog_state_` records the absence of a new projection.
- [ ] Transfer tree, sorting, view settings, selection, search and counters from `Browser` to catalog state. Keep the same search scope and sorting keys. The adapter publishes ready strings to `ListView`.
- [ ] Repeat `cargo test --locked -p vetka --lib catalog_state_`.
- [ ] Commit `refactor: move catalog state behind typed commands`.

### 3.C2. Refresh start, workspace, menu and tree

**Files.** `ui/main_window.slint`, `ui/views/{auth_view,home_view,directory_workspace}.slint`, track C components, `src/ui/bindings/catalog.rs`.

**Contract.** Commands 3.C1 and routing 1.4. The existing `open-properties(key)` and `delete-selected()` are adapter inputs. Filter, search and context command are available on any `toolbar-visible`.

- [ ] Tests `catalog_filter_visible_at_min_size` and `catalog_view_`: the filter is visible and resets at 700x490, the height of the list is the same when changing the selection, RMB uses the row ID, Alt+Enter causes the same action, sorting by description is available when the column is hidden. The fixture displays a long DN and 10,000 rows.
- [ ] `cargo test --locked -p vetka --lib catalog_` records discrepancies. Runtime checking of the layout and keyboard is carried out on the assembled application in 3.I.
- [ ] Assemble wide and narrow layouts according to specifications. Remove bottom cards and duplicates. Move counters to “View”, commands to menu. Implement an accessible context menu for the pointer, a compact tree, one status, explicit Empty/Loading/Error. F2, F5, Ctrl+F, Escape and normal navigation remain.
- [ ] Repeat `cargo test --locked -p vetka --lib catalog_`, check 1240x780, 900x600, 700x490.
- [ ] Commit `feat: redesign the directory workspace around the list`.

### 3.P1. Transfer properties and drafts to application state

**Files.** Create `src/app/properties/{mod,draft}.rs`, `src/ui/bindings/properties.rs`; change `src/ui/properties/**`.

**Contract.** `PropertiesCommand::{Edit { window, changes }, Apply { window, changes }, Accept { window, changes }, Cancel { window }}`, `PropertiesSnapshot` contains target, fields, dirty and `SubmitState`. A successful `Accept` closes the window. `Apply` updates the projection and leaves the window. The error saves the draft. Bulk flags remain compatible.

- [ ] Tests `properties_`: `properties_failed_save_preserves_draft` throws a write failure after changing the description, then updating the directory. Compare draft, dirty and open window. Check Apply, OK, Cancel, clear description and update visible line.
- [ ] `cargo test --locked -p vetka --lib properties_` records a previous loss of error or missing command.
- [ ] Migrate drafts and entries to `app/properties`, including inline membership, permissions, and attribute changes. Preserve compatible window features. Resolution of object selection goes through the result of route 1.4.
- [ ] Repeat `cargo test --locked -p vetka --lib properties_`; each of the failure and success tests must be found.
- [ ] Commit `refactor: own property drafts and saves in the application layer`.

### 3.P2. Refresh individual windows and property tabs

**Files.** `ui/properties/**`, `src/ui/bindings/properties.rs`.

**Contract.** Commands and snapshots 3.P1, `WindowFrame`, primitives from tasks 2.2–2.3. The existing `ok_clicked`, `cancel_clicked`, `apply_clicked` remain adapter inputs.

- [ ] Tests `properties_layout_`: with a minimum width, all 10 tabs are available for the user and computer, “Description” is on “General” for each single window; "Apply" corresponds to dirty and the state of the entry. Fixtures build long values, empty participant list, error and Loading.
- [ ] `cargo test --locked -p vetka --lib properties_layout_` records discrepancies.
- [ ] Migrate user, computer, group, OU, resource and mass properties windows. Update the general tabs “Object”, “Security”, attribute editor. Fix buttons, disable recording replay during real operation, maintain access to sections and full values.
- [ ] Repeat `cargo test --locked -p vetka --lib properties_` and smoke at the window minimums.
- [ ] Commit `feat: redesign standalone object property windows`.

### 3.S1. Transfer the search and resolution of objects to a port

**Files.** Create `src/app/search/{mod,resolve}.rs`, `src/ui/bindings/search.rs`; change `src/ui/dialogs/find.rs`.

**Contract.** `SearchCommand::{Run(SearchSpec), Clear, ResolveNames { origin: WindowId, input: String }, AcceptResolved { origin: WindowId }}`. `FindSnapshot` includes criteria, results and status; name resolution returns the status to the string. The commands from the output use route 1.4.

- [ ] Tests `search_scenario_`: before the first search Idle, empty successful output Empty, failure Failed; regular and LDAP search give the same answers in the same set; partial selection returns elements according to the current rules and only to the initiator.
- [ ] `cargo test --locked -p vetka --lib search_scenario_` records the absence of a new circuit.
- [ ] Transfer directory reading, scope selection, name checking and projections to `app/search`. Leave compatible entry point callbacks as wrappers.
- [ ] Repeat `cargo test --locked -p vetka --lib search_scenario_`.
- [ ] Commit `refactor: route search and object selection through typed ports`.

### 3.S2. Refresh search and selection windows

**Files.** `ui/dialogs/{find_window,object_picker_dialog}.slint`, `src/ui/bindings/search.rs`.

**Contract.** Pictures 3.S1 and UI foundation. The normal and LDAP modes and the previous input callbacks are preserved.

- [ ] Tests `search_layout_`: “Find”, “Check names” and cancel are available at the minimum width; error saves LDAP input; Partially resolved names have different statuses, available without color.
- [ ] `cargo test --locked -p vetka --lib search_layout_` records discrepancies.
- [ ] Enter forms and issue into `WindowFrame` and `ContentState`. Long input is fully accessible, large results are checked with `ListView`, the window distinguishes between Idle and completed searches without matches.
- [ ] Repeat `cargo test --locked -p vetka --lib search_`.
- [ ] Commit `feat: redesign criteria search and the object picker`.

### 3.O1. Add secure mass deletion confirmation script

**Files.** Create `src/app/operations/{mod,bulk_delete}.rs`, `src/ui/bindings/operations.rs`, `ui/dialogs/bulk_delete_dialog.slint`; the integrator exports the window to `src/ui/dialogs/mod.rs` and binds the callback in task 3.I.

**Contract.** `OperationsCommand::{RequestBulkDelete { origin: WindowId, ids: Vec<ObjectId> }, ConfirmBulkDelete { request: RequestId }, CancelBulkDelete { request: RequestId }}`. The session stores `PendingBulkDelete { request, session, ids }`. The dialogue receives a snapshot of quantities and goals. The acknowledgment consumes the request once and calls port `delete(id, DeleteMode::ObjectOnly)` for each ID according to the existing semantics. The summary result of the mass operation is saved.

- [ ] Tests `bulk_delete_` on a dummy port: request and cancellation - 0 calls; `bulk_delete_uses_pinned_ids_once` changes the allocation after the request and sends an acknowledgment twice, checking only the original IDs once; `bulk_delete_preserves_guards` checks for protected object failure, no recursion, empty set, and old session. Several identical IDs give one target. The dialog is checked for initial cancel focus.
- [ ] `cargo test --locked -p vetka --lib bulk_delete_` indicates the absence of a safe route.
- [ ] Implement single-use confirmation in `app/operations`, separate window adapter and close as cancel. Global Delete, menu and context actions go through this script after integration. A line with a single target still uses a single acknowledgment. The previous direct mass call is removed from the route during integration.
- [ ] Repeat `cargo test --locked -p vetka --lib bulk_delete_`; check the dialogue signals with the UI foundation.
- [ ] Commit `feat: require explicit confirmation for bulk deletion`.

### 3.O2. Transfer object creation and user wizard

**Files.** `src/app/operations/{mod,wizards}.rs`, `src/ui/bindings/operations.rs`, `src/ui/dialogs/wizards.rs`, `ui/dialogs/{new_user_wizard,new_group_dialog,new_computer_dialog,new_ou_dialog}.slint`.

**Contract.** `OperationsCommand::{OpenCreate { parent: ObjectId, kind: ObjectKind }, NextCreate { window: WindowId }, SubmitCreate { window: WindowId }}`. The form draft and move back are tied to the window. A projection contains a container and a step. The command transmits the password only when saving.

- [ ] Tests `operations_create_`: three user steps with a password and a result, creating a group/computer/OU, an error in the last step saves the open window and entered non-secret fields.
- [ ] `cargo test --locked -p vetka --lib operations_create_` records the absence of an application route.
- [ ] Migrate creation scripts, preserving provider checks and rules. Connect the general framework to the master and short forms, including Empty/Loading/Error.
- [ ] Repeat `cargo test --locked -p vetka --lib operations_create_` and existing E2E creations.
- [ ] Commit `feat: migrate object creation workflows`.

### 3.O3. Transfer operations on an object

**Files.** `src/app/operations/{mod,objects}.rs`, `src/ui/bindings/operations.rs`, `src/ui/dialogs/actions.rs`, `ui/dialogs/{rename,move,reset_password,delete_confirm}_dialog.slint`.

**Contract.** `OperationsCommand::{OpenObjectAction { id: ObjectId, action: ObjectAction }, SubmitObjectAction { window: WindowId }}`. `ObjectAction` distinguishes between rename, transfer, password reset and deletion; Buffer and enable/disable commands pass typed targets through routing. A single delete passes recursion from an existing explicit acknowledgment.

- [ ] `operations_object_` tests: rename, move, password reset, secure delete, empty container delete and explicit subtree delete. Check assignment errors and existing enable/disable and object buffer semantics.
- [ ] `cargo test --locked -p vetka --lib operations_object_` records the absence of an application route.
- [ ] Move the workflows into `app/operations/objects.rs` and use the shared structure in all four forms. Preserve the public controller wrappers. Bulk moves follow the previously agreed constraints.
- [ ] Repeat `cargo test --locked -p vetka --lib operations_object_` and existing single delete and password reset tests.
- [ ] Commit `feat: migrate typed object action workflows`.

### 3.O4. Transfer domain administration

**Files.** `src/app/operations/{mod,domain}.rs`, `src/ui/bindings/operations.rs`, remaining domain sections `src/ui/dialogs/{actions,wizards}.rs`, `ui/dialogs/{fsmo_dialog,raise_dfl_dialog,delegation_wizard}.slint`.

**Contract.** `OperationsCommand::{OpenDomainAction { container: ObjectId, action: DomainAction }, SubmitDomainAction { window: WindowId }}`. `DomainAction` distinguishes between FSMO, domain level and delegation. Selecting delegates uses route 1.4. The snapshot contains the current step, setting and status of the operation.

- [ ] `operations_domain_` tests: successful role transfer, failed domain controller, promotion and multiple delegate selection with return to original master. Check for empty target and save error.
- [ ] `cargo test --locked -p vetka --lib operations_domain_` records the absence of an application route.
- [ ] Transfer the three scenarios and apply the general framework. Preserve existing provider checks and rules. Connection stubs retain the same behavior.
- [ ] Repeat `cargo test --locked -p vetka --lib operations_domain_` and `cargo test --locked --test full_ui_e2e_test`.
- [ ] Commit `feat: migrate domain administration workflows`.

### 3.I. Connect tracks, remove bypasses and close gate 3

**Files.** `src/bootstrap.rs`, `src/ui/{mod,directory,window_manager}.rs`, `src/ui/bindings/mod.rs`, `src/ui/dialogs/mod.rs`, `tests/{full_ui_e2e_test,architecture_boundaries_test}.rs`. Corrections in feature files are made by the owner of the corresponding track.

**Contract.** The assembly point registers adapters, the session publishes snapshots, `WindowManager` controls the visible window. The old public routes outside lead through the same application commands. Legacy path exceptions no longer apply to the new UI.

- [ ] Add `test_e2e_catalog_properties_window_routes` and `test_e2e_bulk_delete_routes_require_confirmation`. Go through RMB/Alt+Enter and search → properties for supported types, call the window again, edit/cancel, select with return. For menus, contextual actions, top bar if it causes deletion and Delete key, check 0 entries before confirming, cancel, then delete only snapshot of targets.
- [ ] Run `cargo test --locked --test full_ui_e2e_test` and bounds check. The old route with a direct delete call should fail the new end-to-end test.
- [ ] Connect tracks. Remove or isolate duplicates from `Browser` and old controllers. Search for `delete-selected`, `delete_selected` and `open-delete` for all active routes, including `workspace_table.slint`, where the line handler can intercept Delete before `home_view.slint`. With multiple selection, the key leads to a mass confirmation from both handlers. Remove local design literals and direct provider imports from the UI from the updated Slint files.
- [ ] Repeat end-to-end and architectural tests. In a live application, go through the matrix of sizes and states, focus, keyboard routes, updating after saving, RMB and raising an existing window. Check confirmation of the protected object and the absence of a record when closing the window. Perform gate procedure 3.
- [ ] Commit `feat: integrate and verify the directory UX migration` and commit the results of gate 3 for the same revision.

## Gate procedure after stages 1, 2 and 3

Execute both commands from the project root on the same revision being checked:

```sh
cargo build --locked
cargo test --locked --workspace
```

| Gate | What is further confirmed |
| --- | --- |
| 1 | Architectural constraints, bridging, routing, read/write from command to snapshot. Screen files unchanged |
| 2 | Compilation of Slint fixtures, contrast, states and availability of basic primitives. Screen files unchanged |
| 3 | Pass-through routes and no direct directory calls from the new UI. Matrix of states, sizes and window management, including mass deletion confirmation |

If dependencies are available in the sandbox, the executor runs the commands itself. If Slint 1.19.0 is not in the cache and access to the registry is blocked, the executor reports the gate number, the exact revision or corresponding set of changes, and a dependency fetch error. The user runs both commands locally and reports the results. Until two successful results are received, the gate status is “awaiting local verification.” If there is a crash, fix the cause at the same stage and repeat both commands for the corrected revision. At the third gate, visual checks are carried out where the running application is available.

## Specification compliance with tasks

| Specification item | Tasks |
| --- | --- |
| Layers, state, contracts, errors, compatibility | 1.1–1.5, 3.I |
| Tokens, contrast, general states and a set of controls | 2.1–2.3, 3.I |
| Start, catalog, size presets, tree, filter, menu | 3.C1, 3.C2, 3.I |
| RMB → properties, separate window, description, tabs | 1.4, 3.C2, 3.P1, 3.P2, 3.I |
| Search, result in the initiated window | 1.4, 3.S1, 3.S2, 3.I |
| Creation, operations with objects and domain | 3.O2–3.O4, 3.I |
| Mass deletion confirmation | 3.O1, 3.I |
| Matrix Empty/Loading/Error, readability and scale | 2.3, all visual tasks of stage 3, 3.I |
