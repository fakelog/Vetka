# Design specification: Complete Vetka UI for ADUC replacement

- **Date:** 11/20/2026
- **Status:** Under approval (Brainstorming / Design Doc)
- **Target phase:** Roadmap, stage “Interface on demo data, up to M1”
- **References:** [Product specification](../../Vetka-ADUC-Spec.md), [Product roadmap](../../Vetka-ADUC-Roadmap.md)

---

## 1. Context, purpose and objectives

### Purpose
Vetka is a Rust and Slint desktop replacement for the Microsoft Active Directory Users and Computers snap-in (`dsa.msc`, available through RSAT) targeting Fedora KDE and Windows 11.
The initial phase implements the complete graphical interface on an offline, in-memory demo directory. Operators and administrators can exercise workflows, property pages, wizards, menus, and commands before LDAP and Kerberos are connected.

### Goals
1. **Full UI reference ADUC coverage:**
   - Main console with a full tree of standard containers (*Builtin, Computers, Domain Controllers, ForeignSecurityPrincipals, Managed Service Accounts, System, Users, LostAndFound*, user OUs, virtual node *Saved Queries*).
   - Main menu (*File, Action, View, Help*), toolbar with standard actions (*Back, Forward, Up, Cut, Copy, Paste, Delete, Properties, Find, Filter, Update*).
   - Display modes: **Advanced Features switch** , affecting the visibility of system containers (*System, LostAndFound*) and property tabs (*Attribute Editor, Security, Object*).
   - Dialog of detailed object search (**Find Objects**) with tabs for classes, fields and a manual LDAP filter.
   - Object selection dialog (**Object Picker / Check Names**) with object types and search areas.
   - Wizards for creating new objects (**New User, New Group, New OU, New Computer, New Contact, New Shared Folder, New Printer**).
   - Actions on objects: password reset (**Reset Password**), unlock (**Unlock Account**), enable/disable, rename, move (**Move** with OU selection), delete (with protection against accidental deletion), copy user template (**Copy User**), multiple selection and group operations.
   - Properties windows (**Properties**) for all classes with a full set of ADUC tabs.
   - Administrative tools: delegation wizard (**Delegation of Control Wizard**), FSMO role management (**Operations Masters**), raising the domain functional level (**Raise Domain Functional Level**), domain and controller connection dialogs.
   - Universal editors: **Attribute Editor** with specialized field types (strings, numbers, GeneralizedTime/FILETIME, Boolean, DN, Hex/Binary, multi-valued lists) and **Security / Advanced Security** (DACL, SACL, Owner, Effective Access calculation).
2. **Multi-window operation mode:**
   - By explicit user choice, property cards, wizards, search dialogs, and administrative utilities are opened in  **separate, independent windows of the operating system**  using Slint (`Window`), reproducing the classic behavior of an MMC/ADUC administrator workstation.
3. **Full-featured in-memory backend (`DemoDirectory`):**
   - Extends directory data structures to store the full range of AD attributes, membership associations, password policies, security descriptors, FSMO roles, and simulated operation results (success, conflict, rights denied).

### Non-Goals at this stage
- Real connection to the LDAP/LDAPS/Kerberos server (this is the M1+ stage).
- Group Policy Management (GPMC / `gpedit.msc`) and DNS Server (separate MMC snap-ins).
- Write to a real working Active Directory domain.

### Anti-Goals
- Creating static “pictures” or “stubs” where buttons are not clicked, fields are not saved, and windows are not updated. All interface elements should be interactive and reflect changes in the directory session.
- The main window is blocked or the interface freezes.

---

## 2. Architectural approaches and choices

### Approaches considered
1. **Approach 1: Modal blinds and overlays within a single window.**
   - *Pros:* Single OS window, simple layout, no window manager.
   - *Cons:* Cannot open both a user card and a group card for membership mapping; does not match the behavior of RSAT ADUC.
2. **Approach 2: Separate independent OS windows for property cards, wizards and dialogs (User selected).**
   - *Pros:* 100% match with the classic experience of a system administrator in `dsa.msc`; the ability to open several property cards in parallel; natural work with multiple monitors.
   - *Cons:* Requires coordination of window lifecycle and shared state in Rust.
   - *Rationale for choice:* The user chose option 2 to achieve maximum authenticity and convenience for the administrator.

---

## 3. Decomposition and modular structure (for parallel agents)

For implementation, the architecture is divided into **4 isolated domains** , which allows you to safely distribute work between independent parallel agents (`dispatching-parallel-agents`):

```
                       ┌───────────────────────────────┐
                       │  Domain 1: Demo Directory     │
                       │  State & AD Schema Engine     │
                       │  (src/directory/)             │
                       └──────────────┬────────────────┘
                                      │
            ┌─────────────────────────┼─────────────────────────┐
            ▼                         ▼                         ▼
┌───────────────────────┐ ┌───────────────────────┐ ┌───────────────────────┐
│ Domain 2:             │ │ Domain 3:             │ │ Domain 4:             │
│ Properties Windows    │ │ Wizards & Dialogs     │ │ Main Console Shell    │
│ (User, Group, Computer│ │ (New User/Group/OU,   │ │ (Menu, Tree, Toolbar, │
│  OU, Attr/Security)   │ │  Find, Picker, FSMO)  │ │  Table, Window Mgr)   │
│ ui/properties/        │ │ ui/dialogs/           │ │ ui/views/, ui/main... │
└───────────────────────┘ └───────────────────────┘ └───────────────────────┘
```

### Domain 1: Demo Directory, AD Attributes and Operations (`src/directory/`)
- **Types and structures:**
  - `AdAttributes`: extended set of AD fields (names, logins, contacts, organization, account, UPN, SAM, logonHours, userAccountControl flags, pwdLastSet, accountExpires, profilePath, homeDirectory, homeDrive, scriptPath).
  - Group membership: direct membership, `memberOf`, `primaryGroupID`.
  - Security model: `SecurityDescriptor`, ACE (Allow/Deny, Rights, Subject) list, Effective Access calculation.
  - Saved queries: structure `SavedQuery` (name, area, LDAP filter).
  - Domain information: FSMO roles (RID, PDC, Infrastructure), domain controllers, functional level (2016..2025).
- **Provider interface (`DirectoryReader`, `DirectoryEditor`, `DirectoryAdmin`):**
  - Full CRUD for users, groups, computers, OUs, contacts, shared folders, printers.
  - Search with filtering by classes, fields and LDAP syntax.
  - Management operations: password reset, unlock, enable/disable, move, rename, copy, delete (taking into account the protection flag against accidental deletion).
  - Modification of arbitrary attributes in the Attribute Editor.

### Domain 2: Object Properties Windows (`ui/properties/` and `src/ui/properties/`)
- User properties window (`UserPropertiesWindow`):
  - Tab **General** : First name, Initials, Last name, Display name, Description, Office, Telephone, E-mail, Web page.
  - Tab **Address** : Street, P.O. Box, City, State/province, Zip/Postal code, Country/region.
  - Tab **Account** : User logon name (UPN + domain suffix), User logon name (pre-Windows 2000), Logon Hours (graphical schedule grid), Log On To (list of allowed workstations), Account flags (password change at next login, change prohibited, unlimited password, account disabled, smart card, reversible encryption), Account expiration date (Never/Date).
  - Tab **Profile** : Profile path, Logon script, Home folder (Local path or Connect drive to UNC).
  - Tab **Telephones**: Home, Pager, Mobile, Fax, IP phone, Notes.
  - Tab **Organization**: Title, Department, Company, Manager (with Change/Clear buttons), Direct reports (list of subordinates).
  - Tab **Member Of Groups (Member Of)**: List of groups, buttons Add... (opens Object Picker), Remove, Set Primary Group.
  - Advanced Mode Tabs (**Advanced Features**):
    - **Object (Object)**: Canonical name, Object class, Created, Modified, Update sequence numbers (USN), checkbox for protection against accidental deletion.
    - **Security**: List of subjects and permissions, Advanced button for detailed editor (DACL, SACL, Owner, Effective Access).
    - **Attribute Editor**: Schema attribute table, filters, editing values ​​by type (String, Integer, Boolean, Multi-string, GeneralizedTime, Hex/Binary, DN).
- Group properties window (`GroupPropertiesWindow`):
  - **General**: Group name, Group name (pre-Windows 2000), Description, E-mail, Group scope (Domain Local, Global, Universal), Group type (Security, Distribution).
  - **Members** : List of participants, Add... and Remove buttons.
  - **Member Of Groups (Member Of)**: Groups to which this group belongs.
  - **Managed By**: Assigned manager, “Manager can update membership list” checkbox.
  - Tabs *Object, Security, Attribute Editor*.
- Computer properties window (`ComputerPropertiesWindow`):
  - **General**: Computer name, DNS name, Role, Description.
  - **Operating System** : Name, Version, Service Pack.
  - **Member Of** , **Location** , **Managed By** .
  - **LAPS (Windows LAPS)**: Administered account, expiration time, show password button.
  - **BitLocker Recovery Keys**: List recovery key IDs and show recovery password when requested.
  - Tabs *Object, Security, Attribute Editor*.
- Properties windows for OU, Contact, Shared Folder and Printer.

### Domain 3: Creation Wizards and Service Dialogs (`ui/dialogs/` and `src/ui/dialogs/`)
- **Creation Masters:**
  - `NewUserWizard`: Step 1 - Full name, display name, logins (UPN and SAM). Step 2 - Password, confirmation, checkboxes (change at login, prohibit change, unlimited, disabled). Step 3 - Final summary and Done button.
  - `NewGroupDialog`: Group name, SAM name, selection of Group Scope (Domain local, Global, Universal) and Group Type (Security, Distribution).
  - `NewUnitDialog`: Department name, “Protect object from accidental deletion” checkbox.
  - `NewComputerDialog`, `NewContactDialog`, `NewSharedFolderDialog`, `NewPrinterDialog`.
- **Action dialogs:**
  - `ResetPasswordDialog`: New password, confirmation, checkboxes “Require password change at next login” and “Unlock account”.
  - `MoveDialog`: Domain and OU tree for selecting the target relocation container.
  - `RenameDialog`: New object name and update of associated attributes.
  - Deletion confirmation dialog with checking protection against accidental deletion and cascade deletion of child objects.
- **Search and selection dialogs:**
  - `FindWindow`: ADUC search window. *Find* drop-down list (Users/Contacts/Groups, Computers, Printers, Shared Folders, Custom Search). Field *B*: select a domain or specific OU via Browse. Standard criteria tab (Name, Description) and Advanced/LDAP filters tab. A table of search results with the ability to open properties or a context menu for any found object.
  - `ObjectPickerDialog`: Dialog for selecting objects for lists of participants and permissions. Buttons *Object Types* (object types), *Locations* (search areas), name entry field and *Check Names* button (checking names with auto-completion and ambiguity resolution).
- **Administrative dialogs:**
  - `DelegationWizard`: Control Delegation Wizard for OU/Domain. Select users/groups, select standard standard tasks (password reset, account management, group membership) or custom tasks (by object classes and permissions).
  - `FsmoDialog`: Dialogue of roles of operation masters (RID, PDC, Infrastructure) with display of the current controller and a button for changing the role.
  - `RaiseDflDialog`: Dialogue for increasing the functional level of a domain with the current level and a list of available levels.

### Domain 4: Main Console and Integration (`ui/`, `src/ui/`)
- Main console window (`MainWindow` / `HomeView`):
  - Fully functional top level menu:
    - *File* (Connect to domain, Connect to domain controller, Exit).
    - *Action* (Create -> User/Group/OU/..., Properties, Delete, Rename, Move, Reset Password, Find...).
    - *View* (Toolbar, Catalog Tree, Column Settings, **Advanced Features**, Update).
    - *Help* (About the Vetka program).
  - Toolbar with standard ADUC icons.
  - Catalog tree: a full set of system containers and support for saved queries (*Saved Queries*).
  - Table of objects: multiple selection of rows (Ctrl/Shift-click), sorting by columns, context menu by right-clicking on a line or empty space.
  - Window manager in Rust (`src/ui/window_manager.rs`):
    - Register of open property windows and dialogs.
    - Ensuring that a window opens for a specific GUID of an object (re-clicking on the properties of an already open object activates the existing window, rather than creating duplicates).
    - Synchronization: When you change an object's data in one properties window or dialog, all other open windows and the main view instantly receive the updated data.

---

## 4. Architectural solutions and contracts (based on review results)

1. **Transactional card model (Apply / OK / Cancel):**
   - Each properties window, when opened, creates a local snapshot of the object (`DraftCopy`).
   - Changes to fields are accumulated locally in the window without being immediately rewritten to the directory; Change flag `is_dirty` is monitored.
   - **Apply button** saves the snapshot to `DemoDirectory`, resets `is_dirty` and notifies the remaining windows/table of the update.
   - Button  **“OK”**  applies the changes in `DemoDirectory` and closes the window.
   - Button **Cancel** closes the window, discarding all unsaved changes.

2. **Attribute model: hybrid approach:**
   - All standard AD attributes (`sAMAccountName`, `userPrincipalName`, `displayName`, `mail`, `memberOf`, `logonHours`, `userAccountControl`, `accountExpires`, etc.) use strongly typed fields in Rust structures (`UserAttributes`, `GroupAttributes`, etc.), which guarantees type safety and direct binding to Slint properties.
   - For the **Attribute Editor** tab and schema extensions, the structure contains a dynamic `HashMap<String, AttributeValue>` that is automatically synchronized with typed fields. This gives both the speed of layout of standard forms and the unlimited flexibility of the universal attribute editor.

3.  **Engine simulation depth in memory:**
   - For the search window (*Find*) and *Saved Queries* in `DemoDirectory` a parser of basic LDAP filters (equality, masks `*`, logical `(& ...)` and `(| ...)`) is implemented for key directory fields.
   - The *Effective Access* tab simulates permissions using the roles and group memberships of test objects (Administrator, Help Desk, and Standard User).

4. **Topology and domain controllers:**
   - A demo forest `vetka.example` is created in memory with two controllers: `DC1` (main controller, current holder of the FSMO roles RID, PDC, Infrastructure) and `DC2` (partner).
   - The Connect to Domain Controller dialogs and FSMO role transfers functionally change the active DC and role holder in the application state.

5. **Multi-selection:**
   - When selecting several objects, mass commands are active: move, delete, enable/disable, add to group.
   - When you click “Properties” for several objects of the same class, a composite window of group properties opens (`MultiUserPropertiesWindow`), where the checkbox next to each common field (Description, Department, Company, Manager) activates the recording of this value in all selected objects.

6. **Window hierarchy and modality:**
   - Primary windows (Main Console, Object Property Cards, Advanced Search Window Find, New User/Group/OU Wizards) open as independent OS windows on the desktop.
   - Auxiliary dialogs (Object Picker, deletion confirmation, entering a new password, selecting a target OU) are embedded as modal overlays/curtains on top of the corresponding window, eliminating desynchronization of focus and window stack in Linux and Windows window managers.

---

## 5. What is left to the discretion of the developer (Builder Freedom)
- A specific palette and icons for the visual style (within the existing `design.slint`, pure corporate Fluent/KDE style).
- Internal breakdown of auxiliary widgets (checkboxes, input fields, TabWidgets).
- Exact hotkey combinations (Del to delete, Enter/Alt+Enter for properties, F5 to update, Ctrl+F to search).
