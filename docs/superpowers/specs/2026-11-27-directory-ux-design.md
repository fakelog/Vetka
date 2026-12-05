# Vetka - catalog console design

November 27, 2026 Approved

## Purpose and approach

Vetka is a working console for the directory administrator. In a typical task, the administrator finds an object through a tree or search, checks that he has selected the right entry, and opens properties or runs a command. The table must remain in place while the user selects rows, opens menus, and edits an object.

| Approach | What gives | Solution |
| --- | --- | --- |
| Console around the list and separate property windows | Width for names and columns. Actions on an object are available from the context menu. The workplace is saved behind the open properties window | At the heart of the project. A separate window from RMB is a user requirement. Full-width table and single context command line - proposed solutions |
| Console with side inspection | Speeds up reading information when iterating over objects, takes up the width of the table, and adds a second property view | Considered at the layout selection stage |

Coverage includes demo entry, catalog, search, object selection, properties, work dialogs and wizards. Work is carried out on Rust and Slint 1.19.0 with the current Winit and software renderer. Connecting to real AD, changing providers, implementing menu item stubs, and changing operation rules require their own amount of work. Public properties and callbacks, external event contracts, existing signatures and domain rules are preserved through the compatibility adapter. New internal contracts are determined by the architectural section.

## Hierarchy and commands

| Surface | What should be read in the first two seconds | Main action |
| --- | --- | --- |
| Start | This is a demo session, the domain and lifetime of the changes are visible | “Open directory” |
| Directory in root or OU | Current container and list of objects | “Search by domain” or enter a visible container. "Create" leads to existing masters in the current container |
| Fast dispensing | Shows results for the entire domain and shows applied query text | Select object. Clear returns a representation of the current container |
| Single selection | One row selected, table position maintained | “Properties” via RMB. Commands for an object are collected in the menu |
| Bulk selection | The number and composition of the selection in the table are visible | “Actions” in the row above the table. Operations and their limitations correspond to existing controllers |
| Search by criteria | The query area, selected mode and results are visible | “Find” |
| Select objects | You can see which names are entered and which are allowed | “Check names”, then “OK” according to current rules |
| Properties | The name, object type and current tab are visible | “Apply” for modified form, “OK” to complete |
| Creation and operations | The action and goal are visible, the current step is shown in the wizard | "Next", "New", "Move", "Rename", "Reset Password" or "Delete" by context |
| Domain management | The target, the affected role or level and the current values are visible | Action of the current window. The dangerous command is visually separated from the data reading |

The top panel contains the application menu and access to the tree. The Up transition is located at the directory path. Quick search is located above the columns. “Search by criteria” is available through the menu and Ctrl+F. Domain summary cards and bottom highlight cards are removed from the workspace. Summary counters for users, groups, and computers are available upon request from the View menu in a simple popover. The status at the bottom remains a compact text string for the number of objects and operation messages.

The View → Toolbar switch retains control of additional Refresh and Advanced shortcuts. Both commands are also available through the View menu. Search, filter, New, Actions and tree management are available at any switch value.

### Properties and selection

1. Right click on a line selects that particular line and opens a menu at the pointer. The keyboard shortcut menu is bound to the focused line. “Properties” is the first menu item. The edges of the window limit the position of the menu.
2. "Properties" calls the existing `DirectoryUi.open-properties(key)`. A separate window of the corresponding object type appears on the screen. A repeated call for the same object uses an existing instance of the visible window via `WindowManager`. Window raising and focus are checked on real Winit; the solution is limited by the available window API.
3. Left click only selects the line. Alt+Enter and the menu “Action → Properties” open the same window. Double click and Enter open the container or properties of the leaf object based on the current behavior. F2, F5, Delete, Ctrl+F and Escape save the assignment. When closing properties, the focus is checked to return to the row, if it is still available, or to the table.
4. The “Description” field is edited on the “General” tab of existing user, group, computer, OU and resource windows. Check saving through “Apply” and “OK”, cancel, as well as updating the column after saving. Editing at the bottom of the directory disappears. Property `draft` and event `save-description` remain part of the existing contract.
   - The lower editor is already reporting a write failure. In the properties, some controllers ignore the current `Err` from `update_attributes`. A suggested UI edit when migrating the editor is to display this result inside a separate window, save the draft, and keep the window open when rejecting via “Apply” or “OK.” The retry uses the same write operation. This change only affects result processing in the window controller and local message binding, preserving existing domain rules, public events and signatures. Acceptance includes a fixture returning `Err`.
5. “Open” for a container is available by double clicking, Enter and in its menu. “Move”, “Reset Password”, “Rename” and “Delete” are in the object menu as applicable. “Deselect” is available in the context bar above the list. The “Actions” button in it replaces “Create” when selected and uses the same commands as the corresponding menu. The height of this area is constant across zero, one, and multiple selections in each width mode.
6. Ctrl/Shift leaves the existing multiple selection method. In mass mode, the “Actions” button and Alt+Enter are routed to the current mass property handler, and RMB on a line saves the current semantics of selecting a single target. The Bulk Properties window uses the existing field-by-field application flags. The controller now differentiates mass properties windows based on the number of objects, and Move gets an empty key for multiple selections. These are separate problems for controllers to negotiate. The design does not promise a fix for bulk transfer or window reuse for two different sets of the same size.
7. Single deletion preserves confirmation and existing security rules. In step 3, all bulk delete routes, including Delete, open a separate confirmation. The dialogue shows the number and selected targets. The operation uses a snapshot of the identifiers at the time of opening. Canceling, closing, or changing a session leaves the directory unchanged. Confirmation uses existing deletion rules without recursion. Detailed processing of the result for each object remains a separate solution. Delete is located at the end of the list of commands, highlighted in text and color, separated from the regular commands. In delete dialogs, the initial action is cancel; Enter does not confirm deletion without explicit focus on the button.

## Layout and resize

Dimensions refer to logical pixels. The main shell is designed for 1240x780 and a minimum of 700x490. Modes depend on the available width, including tree hiding and system scaling.

| Condition | Behavior |
| --- | --- |
| Window width from 1080 px | Tree 240 px wide, table fills the rest. Menu, path, search, filter and contextual actions are visible |
| Width from 880 to 1079 px | Tree 208 px. If there is not enough space, contextual commands are collapsed into “Actions”. Names and type remain visible |
| Width from 700 to 879 px | The tree is collapsed by default, it can be opened on top of the directory via “Tree”. Returning the width restores the user's visibility state. Closing the panel returns focus to the button. Search and filter occupy the first line, context or number selected and command - the second |
| Available table width less than 560 px | Table shows name and type. Description is available in properties. The Sort item in the compact menu retains access to all existing sort keys, including description. The active key and direction are indicated |
| Window height 490–579 px | Compresses vertical spacing. Search, filter, commands and status remain on the screen. The list or form body scrolls |
| Separate windows from current minimums | The form grid goes into one column, the long heading is moved or shortened with access to the full value. The header and bottom commands are fixed. When the tabs are full, a compact list of sections is available with the current section in the signature |
| Large lists and long values | The main table remains at `ListView`. The search, members, attributes and tree are tested on a large set and move to `ListView` where lazy row mapping is required and the existing index model is suitable. Full value available when focused or in open properties |

Query, filter, sort, selection and current container are preserved when changing layout. To explicitly distinguish between states without results, the interface considers simultaneously the query, the active filter, and the number of rows. When there is a filter and zero rows, the wording “No objects by filter” is used with the action “Reset filter”. A valid query result null has its own text. The full name, DN and path are available from the focused element or from properties, with the ability to copy the value where it is provided by the existing model. Menus and panels are not cut off by window borders.

## Design tokens and base components

Retains the light theme with green accent. Below is a specific starting palette for one general Slint theme. All text roles, surface and border shades, sizes, paddings, radii, icon sizes, thresholds and transition times are taken from tokens or calculated from the parent sizes. The SVG color source is the `colorize` token for work icons. Colored branding details are considered part of the asset. `0` for reset and `1 px` for separator thickness - not padding, a separate token is used for thickness.

| Role | Meaning |
| --- | --- |
| Canvas/surface/hover/selected | `#F4F6F4` / `#FFFFFF` / `#EEF3EF` / `#E5F2E9` |
| Text/secondary/off | `#152720` / `#51665E` / `#4F6057` |
| Surface disabled/separator/control border | `#E8EDE9` / `#D0DBD4` / `#73867B` |
| Accent / hover / pressed / text on accent | `#06674E` / `#087A5C` / `#044F3C` / `#FFFFFF` |
| Focus/focus on dark background | `#06674E` / `#6EE7B7` |
| Sidebar / hover / selected / primary and secondary text | `#163228` / `#224739` / `#2B5745` / `#FFFFFF` and `#C8DDD2` |
| Dangerous action / hover / pressed / text | `#C5221F` / `#A81C19` / `#8B1412` / `#FFFFFF` |
| Error message / warning / success / information | `#991B1B` to `#FEF2F2` / `#78350F` to `#FFFBEB` / `#14532D` to `#F0FDF4` / `#1E40AF` to `#EFF6FF` |

- Indent scale – 4, 8, 12, 16, 20, 24, 32 and 40 px. Starting metrics - line 32 px, controls 32/36 px, minimum icon area 24 px, radii 4/8/12 px. Color highlight bar and focus outline are separate metrics.
- Four levels of typography - 24/32 px heading (700), 16/24 px section heading (600), 14/20 px main text (400, label 600), 12/16 px secondary text (400/600). The first number sets the text size, the second - the target vertical rhythm of the layout. The basic choice is the system family with Cyrillic alphabet. Check Windows and Linux; a specific family is configured centrally if the system selection does not produce an equally readable Cyrillic alphabet.
- Text in all states shown, including disabled, has a contrast of 4.5:1 against the actual background. Significant borders and focus - from 3:1 to the adjacent background. The focus on the filled button is separated by a light gap. Disabled is distinguished by background, cursor and input inaccessibility, selected by marker and background, error by text and indicator. The color is duplicated by the shape or signature.
- For the pairs specified in the table, the lowest calculated contrast of the text is 5.32:1, the control border is 3.27:1, and the focus indicator in the sidebar is 5.40:1. The final theme check covers the actual combinations, taking into account the background and overlays.
- Foundation components - basic text and icon, button (primary, secondary, dangerous, icon/menu), fields with label and validation, filter switch, list line and title, content state, menu, frame of a separate window with scrolling and pinned actions. `Theme`, `Glyph`, `ActionButton` and `Field` are existing reuse points. Standard Slint widgets are saved where they can be cast to these roles. For states, `TouchArea`, `FocusScope`, `accessible-*` and widget properties are used; pointer and keyboard routes come to the same action.

## State Matrix

The standby state is indicated by the actual signal. In the demo we check the Loading components and the unavailability of reading through fixtures, and the working display of errors is based on already available results and messages. Transitions from synchronous read to provider wait/error require negotiation. Enter and clicking again during an actual operation will not trigger a re-write.

| Surface | Default | Empty | Loading | Error | Edge Cases |
| --- | --- | --- | --- | --- | --- |
| Start | Demo, domain and “Open directory” | No domain name: "Demo directory" instead of an empty block | “Open the directory...” at the scene of action | Show reason and repeat if error message appears | Long name, narrow window, focus CTA |
| Catalog and saved queries | Tree, path, filter, rows | "Container is empty" + "Create" for a supported target. For saved queries, your own text. The active filter gives a separate Empty with reset | Tree and path are stable, list area shows waiting | Work messages of operations in status. Read error when signal present replaces the list area and prompts "Update" | Deep tree, 10,000 rows in check fixture, mixed allocation, long DN |
| Quick display and search by criteria | Query or parameters and results visible | Before the first search - a prompt to enter parameters. After searching without matches - “Nothing found” and editing the query | The entered parameters are visible. Expectation in the area of results | Distinguish between a query error, if provided, and a correct output of 0 rows. Your entry is saved. | Long LDAP filter, thousands of results, narrow output. Search is triggered by previous events |
| Select objects | Entered names, check, result for each line | Format hint and no result before checking | Input and selected context remain visible | Mark by lines what was not found. Confirmation according to current rules | Long names, partial resolution of several names, large number of matches |
| Object properties and mass properties | Name, current tab, fields, actions “OK”, “Cancel”, “Apply” | For lists - your own text “No participants” or equivalent. An editable empty field remains empty. Bulk fields use current application flags | Waiting in the window body. Re-write is blocked during real operation | Error saving single properties is shown in the form with saving draft. Errors without a signal available are covered by the fixture. Partial results of mass recording require separate approval | 10 tabs, many participants, long attributes, window repeated, inaccessible object |
| Create, rename, transfer, password | Fields, source object or container, and action. The wizard shows the current step | First discovery: empty fields with labels. No transfer target: empty list with explanation | Stable header and bottom row of buttons, indicator in the body | `error_message` near the problem area or in front of the lower buttons. Save entered data for existing controller | Last wizard step, long target path, empty input, minimum height |
| Deletion confirmation | Name, type, consequences and cancellation | No object or target unavailable: remove confirmation availability when signal is present | Waiting in body, confirmation blocked during real operation | An existing warning for a protected object or an operation error. Removing a subtree requires the current explicit permission | Long name, protected OU, container with child records |
| Delegation, FSMO and domain level | Delegation step, current role owner or current and target level | No delegates, goals or options available: explanation next to the relevant list | Stable operation target, real waiting status in the body | Show existing message including domain level `error_message`. Other inaccessible errors are checked by the fixture | Long DC name, large list of delegates, important action at the bottom edge of the window |

## Text wireframes

Sketches illustrate the placement of elements. The size chart above defines the switching points.

### Start

```text
+---------------------------------------------+
| Vetka                                       |
|                                             |
|          Open a demo session                  |
|          Domain   vetka.example              |
|          [ Open directory ]                |
|          Changes last until the session ends|
+---------------------------------------------+
```

At 700×490 the shape remains in one column. The long name is transferred inside it, the main button remains visible.

### Catalog, wide and narrow

```text
+-------------------------------------------------------------------+
| Vetka    File   Action   View   Help                 Demo session |
+---------------+---------------------------------------------------+
| Tree        | [Up] vetka.example / Employees                |
| vetka.example | Employees                                       |
|   Employees  | [Search the domain________] [All types v] [Actions v]|
|   Computers  | Name v              Type         Description          |
|               | Sergei Ivanov      User  Support       |
|               | Anna Petrova       User  Accounting     |
|               | [Right-click: Properties, Move, ...]                 |
| End session|                                                  |
+---------------+---------------------------------------------------+
| 24 objects   1 selected                                            |
+-------------------------------------------------------------------+

+----------------------------------------------+
| Vetka  [Tree]     File  Action  View  [?]  |
| [Up] ... / Employees                      |
| [Search the domain________] [All types v]        |
| 1 selected                     [Actions v]    |
| Name v                        Type             |
| Sergei Ivanov                User   |
| ...                                          |
| 24 objects  1 selected                         |
+----------------------------------------------+
```

### Properties in a separate window

```text
+------------------------------------------------+
| User Properties                      [X]|
| Sergei Ivanov / sivanov                        |
| [General] [Account] [Member Of] [More v]   |
|                                                |
| Display name  [Sergei Ivanov_________]      |
| Description          [Technical Support]      |
|                                                |
| [Cancel]                  [Apply] [OK]     |
+------------------------------------------------+
```

At minimum width, signatures are located above the margins. When full, tabs are accessible from a compact list of sections. The content is scrollable and the buttons are available on the bottom line of the window.

### Search by criteria and select a name

```text
+----------------------------------------------+
| Search by criteria                        [X]|
| [Basic] [LDAP]                              |
| Scope: Entire directory    Type [All v]         |
| Name [__________________] [Find]             |
| Description [_____________] [Clear]          |
| Name v          Type            Container      |
| ...                                          |
| 24 found                          [Close]|
+----------------------------------------------+

+----------------------------------------------+
| Select Objects                           [X]|
| Selection scope and type                          |
| Names [sivanov; support______________]       |
| [Check Names]                            |
| sivanov    -> Sergei Ivanov                   |
| support    -> Support group                |
| [Cancel]                               [OK]  |
+----------------------------------------------+
```

Narrow mode folds fields into a column, leaves the search action visible, and scrolls the results pane.

### Master and confirmation

```text
+----------------------------------------------+
| Create User                     [X] |
| Employees / Step 2 of 3 — Password             |
| Password        [________________________]     |
| Confirm password [________________________]     |
| [ ] Change password at first sign-in           |
| Form error message, if applicable           |
| [Cancel]                     [Back] [Next] |
+----------------------------------------------+

+----------------------------------------------+
| Delete object?                          [X] |
| Sergei Ivanov / User                  |
| Shows the impact on the object   |
| and its subtree, where applicable           |
| [Cancel]                           [Delete] |
+----------------------------------------------+
```

The same framework applies to object operations, FSMO, domain level, and delegation. If there is not enough scroll height inside the form, the window keeps the bottom action line visible.

## Application architecture

Vetka remains a local desktop console with a demo provider for the current scope of work. The architecture separates directory scripts from Slint and how data is read or written. Adding a real provider, interprocess communication, or persistent storage will be able to use these boundaries when negotiated separately.

### Layers and direction of constraints

The arrow indicates a resolved dependency in the sources. The application assembly associates implementations with interfaces.

```mermaid
flowchart TD
    Bootstrap["Composition root"] --> UI["UI and Slint adapter"]
    Bootstrap --> Infra["Infrastructure and executor"]
    Bootstrap --> App["Application layer"]
    UI --> App
    Infra --> App
    App --> Domain["Directory domain"]
    Infra --> Domain
```

| Layer | Responsibility | Resolved dependencies |
| --- | --- | --- |
| `domain` - domain | `ObjectId`, types of objects and attributes, connections, rules and invariants, common between providers | Standard library and independent domain type libraries. Without Slint, app, provider and OS specific |
| `app` - scenarios and status | Commands, session state transitions, reading and modifying objects, window routing, application validation, outgoing ports | Domain, own contracts. No Slint, Winit, infrastructure import, network, IPC and file I/O |
| `ui` - input, presentation and shell | Slint, view adapter, error display and localization, control of focus, menus and window instances | Public commands and projections `app`; domain identifiers and enumerations are available through the `app` contract. No provider import, direct calling of domain operations, access to network clients or storage |
| `infra` - implementation of ports | Current demo directory, environment adapters, execution of operations. Future transport, storage, IPC and media when scripted | `app` ports, domain types, infrastructure libraries. Without Slint import and access to mutable session state |
| Assembly point | Select demoadapter, create state and link layers at startup | Can import all layers. Dependency binding is located here, scripts are executed by `app` |

The port call at runtime goes from `app` to the implementation; in the source code, the interface belongs to the calling layer, and `infra` implements it. The direction is the same for reading and writing. Work with the system buffer and other OS services passes through the port if called in a user script. The current buffer of cutting and copying objects remains the state of the Vetka session. Control of windows, focus, and window system messages remains in the Slint/Winit adapter.

### State Owners and Data Flow

| Status | Owner and lifespan |
| --- | --- |
| Objects, membership, rights, attributes | Provider storage. Now it's `DemoDirectory` for one session. Directory projections in `app` are updated based on read or write results |
| Session and work context | One `SessionState` in `app` with feature states. The current container, open branches, query, filter, sort, selection by `ObjectId`, object buffer and operation states each have one owner |
| Form and draft | Application state of the form by window identifier: target, basic data, changed fields, step, validation and record state. Editing is transmitted through the adapter. Slint uses field projection and temporary input between events. Passwords and keys are excluded from shared snapshots, diagnostic events, and formatted models. The password lives in the input field and in the target command for the duration of recording |
| View and window objects | Slint stores focus, menu position, dimensions, scrolling, hover and intermediate editor state. `WindowManager` owns window handles. The application layer passes the typed opening target, and the UI is responsible for creating and raising the window |

1. Converts an existing Slint callback to a typed intent. For example, `open-properties(key)` becomes `OpenProperties(ObjectId)`, and `apply_clicked()` becomes the apply command for a specific window. Identifiers and modes are parsed at the border; labels and control numbers remain in the UI.
2. The session controller accepts commands sequentially. It checks the preconditions, changes the appropriate part of the state, and calls the port where the effect is needed. State transitions are tested on a dummy port without running a window.
3. The application layer provides an immutable snapshot of the affected feature and, if necessary, a one-time shell action (`OpenWindow`, `CloseWindow`). The UI converts types into Slint properties and model. The snapshot is used to re-render, the shell action is applied once. Changing `DirectoryUi` by an adapter does not itself issue a new command. When you change the form locally, the directory snapshot remains the same. When updating the catalog, the form with changes retains its editable fields.
4. After a successful write, the affected projections are updated. For example, editing a description updates an object's data and its catalog row without changing the filter or selected container. If there is an error, the editor saves the draft and receives a failure status. The semantics of existing bulk operations are preserved during the migration phase.
5. The current demo's fast operations are performed sequentially in memory through the same ports. For future blocking I/O, the framework executor owns the work task and delivers the result to the session owner's queue; The UI is updated only on the Slint thread. The results are transmitted as usual data. Slint handles and `Rc<RefCell<_>>` of the session are not sent to the worker. The network client, timeouts, files and IPC belong to the infrastructure. The decision to start, cancel or retry is made by the application layer.

For background reading, the result is associated with `SessionId` and `RequestId`, and for search also with query parameters. After a session or request change, the late result is ignored. Records for the same purpose are serialized, pending resubmission of the same form is blocked. If the write result is undefined, a retry follows a check of the actual state or an explicit user decision. The framework defines this delivery contract. The actual background and network replay rules are introduced with the provider.

### Contracts and errors

| Border | Suggested types and responsibilities |
| --- | --- |
| UI → `app` | Feature commands, for example `CatalogCommand::Select { id: ObjectId, mode: SelectionMode }`, `SearchCommand::Run(SearchSpec)`, `PropertiesCommand::Apply { window: WindowId, changes: EntryPatch }`. `SearchSpec` carries the area, type and criteria or LDAP expression. `EntryPatch` distinguishes between untouched fields and explicit clearing. Its adapter on the current provider preserves the current persistence rules and bulk form flags |
| `app` → UI | `CatalogSnapshot`, `FindSnapshot`, `PropertiesSnapshot`, one-time shell effects with typed targets. `LoadState<T>` represents `Idle`, `Loading`, `Ready(T)`, `Empty(EmptyReason)`, `Failed(AppError)`. `EmptyReason` distinguishes between an empty container, a filter with no matches, and a search performed with no matches. For records - a separate `SubmitState` with a pending status and a refusal. Separate statuses allow you to save the loaded form in case of a saving error |
| `app` → provider | Ports `DirectoryReadPort` and `DirectoryWritePort` accept domain identifiers and typed queries. Examples `children(ContainerId) -> Result<Vec<Entry>, DirectoryError>`, `find(SearchSpec) -> Result<Vec<Entry>, DirectoryError>`, `lookup(ObjectId) -> Result<Option<Entry>, DirectoryError>`, `update(ObjectId, EntryPatch) -> Result<(), DirectoryError>`. An empty success list, a missing object, and a provider failure are distinguishable in the contract. `ContainerId` applies to an already known reading target; domain checks remain in the existing script |
| Performer → `app` | For background operation `Completion { session_id, request_id, result }`. The result type determines the scenario: directory load, search, or write. The result handler uses the same application state as the command handler |
| Between windows via session | `WindowRequest { origin: WindowId, target: WindowTarget }`. `WindowTarget` contains the operation type and the necessary identifiers. Selecting objects returns `WindowResult::ObjectsSelected { origin, ids }` or cancel. The target and result are mapped to the session and request. Search opens properties, transfer and delete through the same route. The shell registers window adapters, but feature adapters do not directly create windows of neighboring features |

- The provider error has a persistent code, for example `NotFound`, `Conflict`, `PermissionDenied`, `ProtectedObject`, `ContainerNotEmpty`, `Unsupported`, `Unavailable` or `Unexpected`. The provider identifies the code at the point of origin or the structured result of the transport. For diagnostic purposes, the operation context and, if available, the request identifier are provided. The diagnostic cause remains in the infrastructure.
- The application layer adds meaning to the interface. For example, `Validation { field, reason }`, `NotFound { id }`, `OperationFailed { operation, code, recovery }`. `Recovery` specifies the following valid action: correct input, update, retry, or close. The UI localizes these codes. Object content and user input can still be strings. Refusal, argument mode, and request outcome are conveyed by types.
- New contracts are internal. The current `DirectoryReader`, `DirectoryEditor`, export `vetka::directory::DemoDirectory` and Slint callbacks are saved for the duration of the migration. With the demo provider, error typing is added at the point where they occur; a compatible API converts them to the old values ​​and texts. General rules are executed once. The transition adapter for a source that can only return `Err(String)` uses a common error code with the same diagnostics outside the UI; classification by phrases is not applied. Demo reading without individual failures continues to return a successful result. Switching to a new contract does not change the interpretation of LDAP expressions or the rules of operations.
- Temporarily legacy controllers use compatible calls in unmigrated scenarios. These places are listed explicitly and are reduced as features are transferred. The new UI takes snapshots and sends commands. Removal of public compatibility and changes to external events are negotiated separately.

**Coexistence of two paths.** The assembly point creates one demo provider per session. The old façade and new ports access this instance via a crossover adapter. The record is executed in one path and, after a successful mutation, publishes one internal change notification. The session invalidates the affected projections, and the unmigrated directory receives the existing update through the bridge if necessary. Notifications are applied after the recording is complete and the borrowing provider is released. The callback of the old window in transient mode only serves as a notification if the operation has already completed. When a session ends, the assembly point replaces the provider for both parties and discards late updates to the old session. The integrator is responsible for the bridge and checks both routes: old form → new directory and new form → old directory.

### Source decomposition

| Now | Target responsibility |
| --- | --- |
| `src/ui/directory.rs` (1216 lines), `Browser<P>` and `init` | Split tree, allocation, sort and directory context in `app/catalog`. Move window dispatching to application commands, leave data rules in the domain or provider. Leave bindings and translation in `ModelRc` in the UI |
| `src/directory/mod.rs`, `demo.rs` (853 lines) | Transfer values and general rules to `domain`, storage and demoadapter implementation to `infra`. Leave public `directory` as a compatibility facade. Save original datasets and results |
| `src/ui/dialogs/{find,actions,wizards}.rs` (337–503 lines), `src/ui/properties/{mod,user,group}.rs` | Move scripts for searching, working with drafts and recording to application modules. Slint adapters are responsible for reading events and publishing projections. Regular search by window type and criteria go through one verifiable application route |
| `ui/views/directory_workspace.slint` (557 lines), `ui/components/menu_bar.slint` (494 lines), `ui/properties/{user_properties,security_tab,attribute_editor}.slint` | Divide by purpose: catalog context, table and states, command menu, property sections, attribute editors. Common visual primitives are included in the UI foundation |

Target file families. Attachments are created as the actual scripts are migrated.

```text
src/
  bootstrap.rs           application composition
  directory/mod.rs       public facade for existing callers
  domain/
    mod.rs               domain types and invariants
    attributes.rs
    security.rs
    query.rs
  app/
    contracts.rs         operation IDs, status, and errors
    ports.rs
    session.rs
    catalog/
    search/
    properties/
    operations/
  infra/
    demo/                storage and port implementations
    execution.rs         execution and result delivery
  ui/
    bindings/            command and projection adapters by feature
    window_manager.rs
  main.rs                entry point
ui/
  components/            shared Slint tokens and primitives
  views/                 shell and directory
  properties/            property windows and sections
  dialogs/               search, selection, operations, and wizards
```

The files `src/ui/dialogs` and `src/ui/properties` remain compatibility inputs as long as existing tests or code call them. Within the application layer, features are coordinated through sessions and contracts. A module of one feature does not import the internal state of another. The `directory` facade is located next to the layers and is allowed only to existing calls during the migration. `domain`, `app` and the new UI do not import it.

### Options and risks

| Option | Implementation | Testability | Support |
| --- | --- | --- | --- |
| Leave Rust controllers in each window, move common functions to services | Minor changes. Direct calls and distributed drafts are saved | Screen logic often needs to be run with a Slint or headless window | Just for one form, the coordination of the tree, catalog and several windows remains manual |
| **Modular monolith with single session owner and typed ports** | Staged migration behind compatibility adapter. There are no new services and processes | Transitions are checked without Slint, port implementation is replaced by fixture | One place for through condition. The session coordinates, the features execute the scripts, so the dispatcher does not turn into a new `Browser` |
| Separate crates and actors with asynchronous bus | More build and API changes. Queues, lifecycle negotiation, and cancellation handling appear | The direction of dependencies can be checked by the compiler between crates. Need checks for message order and races | Suitable for independent providers or processes where there is a demonstrated need. For the current synchronous demo, increases the cost of diagnostics and changes |

Modular monolith selected. Ports allow you to test rules and replace the demo adapter. The boundaries at this stage are set by the visibility of modules, checking imports and reviews. It is possible to separate the core into a separate crate if independent consumers appear or boundary checking is needed at the Cargo level. Migration risks include double-writing state, overwriting a draft with someone else's update, and changing migration behavior. When a specific feature is transferred to a new owner, the old write path for it is disabled in the same change. Regressions are checked against existing tests and entry point behavior.


## Sales boundaries and acceptance

| Stage | Contents | Transition condition |
| --- | --- | --- |
| **1. Architectural frame - interlocking** | Module boundaries, internal commands, snapshots, ports, status and error types, window protocol and compatibility bridge. The read-write test script goes from the command to the demoadapter and back to the snapshot via a test build point | Checks resolved dependencies, tests transitions, errors, general provider implementation for old and new paths and window result routing. Successful `cargo build --locked` and `cargo test --locked --workspace`. Screen files remain unchanged |
| **2. Tokens and UI primitives - blocking** | General theme, scale, basic widgets and states from the specification. Isolated Slint input checks primitives on first stage contracts | Assembling primitives, checking the palette and states, successful assembly and tests of the working project. Screen files remain unchanged |
| **3. Transferring features and updating screens - in parallel** | Subagents translate individual features into commands, snapshots and tokens and update their interfaces. The same behavior is maintained, except for agreed upon UX changes. `app/operations` adds mass deletion confirmation | Integration tests of routes and manual verification, fulfillment of the acceptance conditions below |

The boundaries of the tasks of the third stage are specified by files. The directory and shell own `app/catalog`, the corresponding UI adapter, `ui/views`, `ui/main_window.slint` and the menu, tree, panel and table components. The properties are owned by `app/properties`, the properties adapter and `ui/properties`. Search and select own `app/search`, search adapter and `ui/dialogs/{find_window,object_picker_dialog}.slint`. Creation, operations (including mass deletion confirmation) and domain management own `app/operations`, its adapter and the rest of the `ui/dialogs` windows. Internal adapter directories correspond to features. The build point, shared session, ports, tokens and integration tests are assigned to one integrator. Changes to the general contract are agreed upon through the integrator before parallel editing of dependent tasks.

Acceptance conditions:

- Updated features use typed commands and snapshots. In their UI there are no calls to the provider, direct changes to domain data, and parsing strings to determine the type of error. Checked loading transitions, write failure, draft and filter saving, and the applicability of the result to the current session.
- Modified UI files do not have color or padding literals outside of the common source. The review covers states and SVG icons used with `colorize`. The indent scale is a multiple of 4 px. The contrast and distinguishability of all actually used pairs, including states, are checked.
- At 1240x780, 900x600, 700x490 and current dialogue minimums, filter, selected type, search and main action are available. Additionally check 125% and 150% system scale where supported. Resize and single selection do not change the height of the list if the window configuration remains unchanged.
- The main action on each key screen is easily recognized. Developer review of visual hierarchy and ASCII layouts covers launch, search, properties, creation, and dangerous action.
- Cover Empty, Loading, Error and edge cases by matrix. Fixtures check representations; integration tests use actual demo signals and current events. A real run is needed to test focus, RMB, keyboard, windows, and layout on each supported platform.
- Any mass deletion path opens confirmation before the first record. Check cancellation, reconfirmation, change of selection and session while the window is open, as well as the existing protection of objects and the absence of recursive deletion in bulk mode.
- Check the chain RMB → “Properties” → a new separate window on the user, group, computer, container and resource. Repeat on another line, with the window of the same object already open, with Alt+Enter, with a long name, when canceling and saving the description. The directory stores the query, filter, sorting, and work context that the current refresh allows.
- After each of the three stages, the audited revision must pass `cargo build --locked` and `cargo test --locked --workspace`. If the sandbox cannot obtain Slint 1.19.0 from the cache or over the network, both commands are run locally by the user. The transition to the next stage or final acceptance is based on the result of both teams. Visual inspection requires an environment with the application assembled. To document this specification, the original UI and Rust were not changed.

## Solutions outside the agreed design

Fixing bulk property window identification, bulk transfer, connecting the real source of read errors, and running asynchronous I/O in the production application will require explicit negotiation. If necessary, these changes are made separately from the visual redesign. Platform windowing errors are evaluated after startup checks and are resolved as changes to the UI framework while saving events and domain operations.
