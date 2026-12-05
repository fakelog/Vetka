# Vetka product specification for replacing ADUC

Revision 1.0 from 11/20/2026 · Draft requirements for development and acceptance · Related document - [Vetka Roadmap](Vetka-ADUC-Roadmap.md).

## 1. Result for the administrator

An administrator opens Vetka from a standard workstation, connects to Microsoft Active Directory Domain Services using a domain account, and performs the applicable operations of the Active Directory Users and Computers (ADUC, `dsa.msc`) snap-in through the graphical interface. A delegated operator works within the permissions granted to their account. Verify directory changes, side effects, and failures against the reference configuration for both roles.

**Replacement criterion.** Publish a coverage matrix for each supported profile. Vetka must cover every applicable command, tab, field, wizard option, and multi-selection operation. Record a gap whenever users must return to ADUC, edit LDAP directly, or run a script to complete a routine operation. For commands that open an external tool in ADUC, verify that Vetka passes the correct object and context. Measure coverage against the applicable workflows.

### Initial state Vetka

| Source in the project | Verified fact | Consequence for development |
|---|---|---|
| `Cargo.toml`, `Cargo.lock` | Package `vetka` 0.1.0, Rust 2021, Slint, Tokio, local `error_handler`. | Consider Rust and Slint as initial project choices. The network and directory layers are yet to be implemented. |
| `ui/views/auth_view.slint` | There is an address, login, password and a remember flag. Continue brings up navigation. | Link transition to the work screen to a successful connection. Implement the storage policy explicitly. |
| `ui/views/home_view.slint`, `ui/main_window.slint` | The main screen contains placeholders. The window title uses the name Vetka. | Tree, table, search and cards are included in the scope of development. |
| `src/main.rs`, `src/ui/navigation/` | Launch and navigation framework. The result of `ui::run()` in `main` is discarded. | Add handling of startup errors and background operations. |

The basis of the assessment is reading the sources. Assembly, connection to the domain and comparative run of RSAT were not performed as part of the preparation of the technical specifications.

### Profiles and boundaries of obligations

| Profile | Explicitly selected target | What the customer accepts |
|---|---|---|
| W - standard ADUC | Windows 11 x64 client on an agreed supported build, Russian and English localization. The reference is a specific RSAT assembly, normal and extended view. | All standard standard scripts in Vetka for administrator and delegated roles. Built-in Windows tools are valid for system dialogs and external reference commands. |
| L - Linux client | The proposed second target platform is Fedora KDE x86_64. The exact version is fixed by stage M0. Unified object and rights model with Windows. | Same results for basic directory operations. For each Windows-dependent function - implementation and testing on Linux or an explicitly designated gap. Full parity on Linux is only declared after all applicable lines have been closed. |
| E - organization profile | W or L plus an explicitly fixed set of components, schema extensions, tabs and commands of the organization, including those installed on admin stations. | All applicable scenarios for this kit. For a different version of the extension, indicate your own result. An unknown extension is shown in the compatibility report. |
| Server matrix | Target DC versions are Windows Server 2016, 2019, 2022, 2025. This is the target of the checks, support status appears based on the result. Capture real combinations of OS version, DFL/FFL, schema and policies. | Minimum one stand for each declared version, mixed domain in a valid configuration, multiple DCs and domains, GC, RODC and delegated OUs. |

Domain boundary - AD DS object management and actions accessible from ADUC. GPO editor, DNS, site and replication configuration as a separate product, forest trust management, Entra ID and MECM console have their own interfaces. Integrations that ADUC itself calls are included in the corresponding profile. The AD Recycle Bin and thin password policies in the ADAC interface are separate possible extensions. Microsoft AD DS object management is required. Compatibility with Samba AD requires a separate stand and support application.

## 2. How to fix exhaustive volume

For ADUC, the set of pages and commands depends on the object class, viewing mode, launch context, installed components, display specifiers and MMC extensions. Therefore, the following catalog is a must-have initial coverage. It is supplemented with all detected elements of the selected standard. The reasons are given in the sources [1], [3], [4].

| ID | Commitment | Result to be checked |
|---|---|---|
| REF-01 | Remove the standard passport. Capture client assemblies, RSAT and DC, language, DFL/FFL, schema version, components, extensions and enterprise console templates. | Stored reproducible clean station and organization station configurations with date and owner. |
| REF-02 | Bypass the menu of root, domain, container, each object type, Find results, saved query, single and mixed selection, regular and Advanced Features. Clear all tabs, fields, wizards, menu/panel/context commands and associated external actions. | Each item, including those that are not available in this context, is assigned a separate line, a reason for visibility and a reproducible fixture. |
| REF-03 | For a row, record profile, build, UI class and path, preconditions, role, command, input, expected result/error, side effects, requirement and test IDs, implementation, status and proof. | Acceptable statuses are “for review”, “blank”, “implemented”, “verified”, “not applicable” with reason. Only "checked" closes the applicable line. |
| REF-04 | When changing RSAT, extension or scheme, compare statements. Changes in versions, scope or status are signed by the product owner and AD administrator. | The new applicable row gets the job and blocks the parity statement for the changed profile until tested. |

Example of a statement line before testing: `W / User / Account / Unlock` · input from Find results · the operator is allowed to write only in the pilot OU · the confirmed lock is expected to be released on the selected DC · USR-05 / T04 · "for testing" status. A separate negative row is needed for the user in the adjacent OU.

### Roles and test data

| Performer | Regular task | Control limit |
|---|---|---|
| Domain user with reading | Find a person, group, computer, or published resource. | Hidden objects and protected values ​​do not appear through search, export, or cache. |
| Help desk | Unlock the user and reset the password in the allowed OU. | Operations with membership and an entry in a neighboring OU give a regular refusal in the absence of the corresponding right. |
| Workstation Operator/Group Owner | Prepare the computer, update the description, change the direct membership of the allowed group. | Foreign OU, protected group and invalid nesting area give separate results. |
| AD Administrator | Rights, inheritance, delegation, controller maintenance and domain operations. | Dangerous actions require a separate, meaningful acknowledgment with the name of the target. |
| Auditor / support engineer | Read the allowed audit, match the operation to the DC and reproduce the failure. | The application uses the privileges of the active session and distinguishes between missing data and access denied. |

## 3. Connection, navigation and search

| ID | Implementation requirement | Minimum acceptance |
|---|---|---|
| SES-01 | Auto-detection of a domain and a suitable DC taking into account the site, manual entry of the DNS domain and FQDN of the controller, list and change of DC/domain. Show actual DC, domain, forest, user and connection destination. | Auto-selection, remote site, manual connection and inaccessible DC give an unambiguous result. |
| SES-02 | When connecting, read RootDSE, naming contexts, schema, supported functions/controls and DC role properties. Distinguish between writable DC, RODC and GC, support multiple domains of one forest and explicit connection to another forest. | Domain switching resets inappropriate links and does not carry over the results, secrets, or rights of another session. |
| SES-03 | SSO of the current Windows user via system context and Kerberos on Linux via user ticket. For an explicit account, support UPN, and on Windows also DOMAIN\\user. Provide a workstation outside the domain with the correct DNS, time and CA trust. | Success, expired ticket, invalid details, unavailable KDC and selected mechanism prohibited are distinguished without revealing secrets. |
| SES-04 | Support secure LDAP with Kerberos/SASL and required signing/sealing or TLS (LDAPS/StartTLS) with name and chain checking by policy. Support channel binding where applicable and required. | A stand with mandatory signing and CBT takes place for the declared combinations. An invalid certificate, an untrusted certificate authority, and an inability to negotiate security result in a failure, with no hidden weakness. |
| SES-05 | To search through the forest, use GC taking into account a set of replicated attributes. Receive the full card and changes through the DC of the corresponding domain. Limit referrals to permitted purposes and context. | The object was found in the child domain, the attribute missing in the GC was read. Editing is done on the specified writable DC. |
| SES-06 | Reconnect, cancel, time out, ticket update and change user. When switching from RODC/GC to writable DC, show the target in advance. | Disconnection before sending and after sending are distinguishable. A recording with an unknown outcome is not automatically repeated. |
| SES-07 | Connection profiles contain valid settings without a password. The default is to use SSO or an in-memory secret for the duration of the session. Persistent storage is only allowed under organizational policy and through system storage. | Exit clears the session state. The connection history and configuration files do not contain details. |

| ID | Catalog navigation | Minimum acceptance |
|---|---|---|
| NAV-01 | Domain and OU tree, standard containers Users, Computers, Builtin, Domain Controllers and other actually existing nodes. Define standard locations through the directory, including redirected containers. | Renamed OU, delegated branch, system and empty container are displayed according to rights and mode. |
| NAV-02 | Normal and advanced view, showing users, contacts, groups and computers as containers when configured accordingly. Consider System, LostAndFound, ForeignSecurityPrincipals, Managed Service Accounts and child objects. | Switching view maintains selection by GUID and shows applicable tabs and children. |
| NAV-03 | List of objects with name, type, description and selectable columns, sorting, current view filter, standard display modes. Maintain visible columns, width and order. | The view filter, subtree search and OU selection give expectedly different sets. |
| NAV-04 | Refresh, Back/Forward, Up, Move to Parent from Result, Open Properties, Context Menu, Action Menu, Keyboard and Multi-Select. | One action from Tree, Table, Find and Saved Query affects the same GUID. |
| NAV-05 | Exports a list with the columns and order of the current view, compatible with consistent Export List formats. Explicitly indicate a filtered, selected, or incomplete set. | A file with Cyrillic alphabet, delimiters and hyphens is read correctly. Formula-like values ​​are safe in table format. |
| NAV-06 | Save profile, view preferences, queries and layout between launches. Enterprise MMC views, taskpads and favorites inventory by EXT-05. | Two users of one station have independent status. Changing a domain does not trigger a request to the previous domain. |

| ID | Search, selection of objects and Saved Queries | Minimum acceptance |
|---|---|---|
| FND-01 | Search by OU, domain and entire directory, selecting the base / one level / subtree area according to applicability. Typical benchmark categories are Users, Contacts, Groups, Computers, Printers, Public Folders, OUs, and General Queries. | For one name in different OUs, separate lines with type and path are shown. |
| FND-02 | Simple search, field criteria, advanced constructor and custom LDAP filter. Support presence, equality, prefix, AND/OR/NOT filters and available server-side matching rules. | Values ​​with Cyrillic, parentheses, asterisk and backslash are correctly separated by the filter syntax. The filter error does not reset the previous output without explanation. |
| FND-03 | Typical queries, including disabled and blocked accounts. For time criteria, show the source, units, and precision limits of the replicated values. | Boundary dates, unspecified value and miscellaneous DC information give an explainable result tested against a standard. |
| FND-04 | Virtual node of saved queries, folders, create, edit, move, rename, delete, restart. Import/export XML ADUC request in both directions. | The real ADUC file is opened in Vetka, the export is returned to ADUC with the same base, area, filter and result. An unsupported field is reported before being rewritten. |
| FND-05 | Dialog for selecting objects for Members, Member Of, Managed By, Manager, ACL and masters. Locations, Object Types, Check Names, advanced search, ambiguity, single/multiple selection. | Namesakes, matching short names in domains and unavailable principals are not replaced as the first result. |
| FND-06 | Page-by-page display, explicit size/time/admin limits, cancellation, partial result and return to the selected object. | On a sample of more than 1,000 objects, the list is not silently cut off; when stopped, the counter indicates the actual number received. |

## 4. Operations on directory objects

| ID | General behavior | Minimum acceptance |
|---|---|---|
| OBJ-01 | The creation wizard opens for allowed child classes. Check required fields, name rules, DN/RDN, conflicts, uniqueness to the extent that the server provides it. | Cyrillic, comma, leading/ending space and matching RDN are handled correctly. Client verification does not replace the DC decision. |
| OBJ-02 | Properties, Apply/OK/Cancel, view unsaved fields, rename and move. Within a domain, support Move, drag and drop, and standard buffer operations. | When changing the DN, the identity by GUID is maintained. Fields and attributes not associated with the action do not change. |
| OBJ-03 | Deleting a sheet and separately deleting an object with children. Show target DN and reach score by visibility, rights, barriers and consequences. Separately treat protection against accidental deletion. | The operation stops on the protected OU. An incomplete count of children was noted. Removing protection is a separate permitted action. |
| OBJ-04 | Copy the user template and other Copy options only for the corresponding classes. The list of transferred attributes and membership should be checked against the standard, taking into account the scheme. | A new independent principal has been created with a new SID/GUID and a separate password. The copy does not receive secrets or unverified rights from the source. |
| OBJ-05 | Group operations and property pages for multiple selection. For mixed values, show “different values”, record only explicitly selected fields. | A mixed set of classes receive applicable commands. The GUID report differentiates between changed, skipped, rejected, and unknown outcome. |
| OBJ-06 | Set boundaries for cross-domain actions. To move within a forest, if it is in the target profile, consider the type, authority, restrictions, and RID Master of both domains. | Separate check on two domains. The operation is not simulated by the create copy/delete source pair. |
| OBJ-07 | The editor resolves the conflict between external change and name/parent change at runtime. Updates the card, shows the affected fields, and offers to reapply only them. | Parallel editing of description and membership is not lost. A disappeared object is not replaced by another object with the same DN. |

| ID | Users and account properties | Minimum acceptance |
|---|---|---|
| USR-01 | New user, copy, rename, disable/enable, delete. To create - first name, initials, last name, display name, UPN and suffix, sAMAccountName, initial password and available flags. | If the password is rejected after creation, the object remains in a secure defined state, the GUID is specified, and completion of the operation is available. |
| USR-02 | General, Address, Telephones and Organization pages. Support primary and secondary values, office, email/web addresses, country, phone numbers, notes, position, department, company, manager and direct reports. | The manager change is checked through manager and the reverse representation directReports. Changing the country consistently changes the associated fields according to the standard. |
| USR-03 | Account - login name and suffixes, legacy name, expiration date, workstations, allowed hours grid and its time zone. | Date transition, never mode, local time and time zones checked by reverse opening in ADUC. |
| USR-04 | All Account checkboxes of this standard: mandatory password change, prohibition of change, permanent password, smart card, sensitivity to delegation, encryption support and other visible parameters. Distinguish between attributes, flag masks, and ACL rights. | Only the target flag or ACE is changed. “User cannot change password” is checked against ACL. Incompatible options have an understandable error. |
| USR-05 | Reset the password by the administrator, require a change at the next login, unlock separately or as part of an allowed action. Comply with the actual password policy, including the resulting user policy. | Two different delegations produce different results. A rejected password or unlock failure is not shown as a complete success. |
| USR-06 | Profile: profile, login script, local home directory or disk and UNC. Compare actions on the shared folder and its ACL with the standard, if the master performs them. | The SMB access error and the result of writing the attribute to AD are visible separately. Existing permissions are not overwritten without appropriate action. |
| USR-07 | Member Of, Primary Group, Object Details, Object/Security/Attribute Editor, Published Certificates and applicable name/certificate mappings. Consider the conditions for the appearance of each tab and command. | Check allowed operations for viewing, adding, exporting and deleting a certificate against the standard and the equivalence of the stored values. |
| USR-08 | Specialized reference pages: Dial-in/NPS, RDS profile, Environment, Sessions, Remote Control, COM+, Password Replication. Personal Virtual Desktop, UNIX Attributes and other installed pages - according to the list of components. | Separate fixture for each accessible page. For compound settings, changing one field preserves the rest, including unfamiliar parts of the value. |
| USR-09 | Delegation page for applicable service and computer users. Reproduce standard options, choice of services/SPN, visibility conditions and domain policy prohibitions. | The right to change the description does not give the ability to change the delegation. The correct list of services and the safety of extraneous parameters are checked. |

| ID | Groups and Membership | Minimum acceptance |
|---|---|---|
| GRP-01 | Creation and editing Security/Distribution, Domain Local/Global/Universal. Check allowed transformations and nesting restrictions by domain, membership, and scope. | Positive and negative examples for each type of transformation are checked against DC. |
| GRP-02 | General, Members, Member Of, Managed By, technical pages. Name, sAMAccountName, description, mail, notes, manager, manager's right to update membership checkbox. | Manager designation and membership write permission are checked separately on the attribute and DACL. |
| GRP-03 | Add/remove users, groups, computers and other allowed principals from cards and context menu. Change only selected direct membership relationships. | If added at the same time by another administrator, both independent records are saved. Repeated addition gives an unambiguous result. |
| GRP-04 | Distinguish between direct membership, primary group and, if shown, nested membership. Handle loops, trusted domains, foreignSecurityPrincipal and unresolved SID. | The primary group is visible even if it is not in memberOf. Deleting a calculated relationship is not disguised as deleting a straight line. |
| GRP-05 | For multi-thousand groups, support range reading of member up to the final range, regardless of the search page size. | In a group with 5,001 members, the first and last are available. Removing one leaves the rest and the parallel added participant. |
| GRP-06 | Group inclusion of selected computers in a deployment group and exclusion of individual members. The UI shows the domain, group DN and the exact change of each member. | In the control OU, 50 test PCs have been added to the SAP target group. Repetition and partial refusal do not remove previous members. The result of acceptance is the state of the AD group. |

| ID | Computers and other classes | Minimum acceptance |
|---|---|---|
| CMP-01 | Creation and preliminary preparation of a computer account, selection of an authorized user/attachment group, supported wizard parameters and creation location. | The specified statement performs a valid test join, subject to applicable account reuse restrictions. |
| CMP-02 | General, Operating System, Member Of, Location, Managed By, Object, Security, Attribute Editor and additional pages available. Display DNS name, type, description, OS/version, control owner and DC attributes. | Values ​​published by the machine itself are separated from editable fields. A disabled station is opened according to AD data. |
| CMP-03 | Rename an object, move, enable/disable, delete and Reset Account. For the reset command, explain the impact on the machine's trust channel, name the selected object. | Changing the object name and the name of the running OS is distinguishable. The reset requires separate confirmation; the result is verified at the test station. |
| CMP-04 | The Manage command and installed tool commands open a specific machine in the appropriate system tool with a valid context. | A station with a different CN and DNS name was selected. The transition is addressed to the desired host. RPC/facility unavailability is explained separately from AD availability. |
| CMP-05 | For DC objects, recognize special cards and actions. For workstations with LAPS or BitLocker, use EXT-03/04. | You cannot send a regular bulk delete or DC account reset via a route for a member computer. |
| OTH-01 | OU: creation, address and description, manager, deletion protection, subtree movement, delegation, applicable properties and child classes. Distinguish an OU from a regular container. | Nested OU moves with children. For a CN container, only operations permitted by the scheme, rights and the selected standard are available. |
| OTH-02 | Contacts: create, name, address, phone numbers, organization, memberships, edit, move and delete. inetOrgPerson: master and pages of the actual established schema, including account operations, if applicable. | The contact does not receive the user's password dialog. The names of contact and user are consistently different in different OUs. |
| OTH-03 | Published shared folders and printers: corresponding classes, master with UNC, placement, search by allowed fields, properties, keywords and resource commands by reference. | Publishing, searching and deleting a directory object are verified separately from the existence of a network resource. |
| OTH-04 | System and standard objects, including Builtin, domain groups, FSPs, service accounts, subclasses and extended schema objects: recognized class, rights, valid properties and operations. | For an unknown class there is a technical card and actions acceptable according to the standard. It is not considered a replacement for the required dedicated page. |
| OTH-05 | The classes and child objects created by extensions, including resource and service objects, are determined by the schema and master inventory. Maintain required, optional, and master-specific fields. | For one custom class with a required attribute, an object is created and then opened by both consoles. |

### Card fields contract

The table specifies the required differences for field implementation and validation. For each additional visible field, M0 records the RU/EN signature, class, value source, modification method, and validation method. The source reference for Microsoft bindings is given in [17].

| Page and field | What should the client read or change | How to detect an implementation error |
|---|---|---|
| Username and Login | Store object RDN, `givenName`, `initials`, `sn`, `displayName`, `userPrincipalName` and `sAMAccountName` separately. | Changing the display name does not itself change the login. The Rename wizard shows the accompanying changes before recording. |
| Address, telephone numbers and organization | Take into account the main and additional numbers, address text, region, index, matched three country fields, `title`, `department`, `company`, `manager`. | After changing the mobile number, additional numbers are saved; manager selection is resolved by object, not by name string. |
| Login, timing, flags | Distinguish between `accountExpires`, `logonHours`, `userWorkstations`, `pwdLastSet`, `lockoutTime`, stored and calculated flags. Related parameters can be stored in multiple attributes and ACLs. | Changing one parameter preserves all others. Expiration, blocking and disconnection are shown as three different reasons. |
| Profile and RDS | `profilePath`, `scriptPath`, `homeDirectory`, `homeDrive` and corresponding RDS structures/providers. For each version of the stand, check the preservation of unaffected fields. | Changing the session timeout does not erase profile and session management settings. |
| Group and participants | `groupType`, `member`, `memberOf` and `primaryGroupID` have different purposes. Type and region are coded together. | Changing type saves area; adding a user is done in the correct group object; primary membership survives re-reading. |
| Managed By | `managedBy` indicates the manager; The contact information displayed belongs to the associated object. The manager's right to change the composition of the group is checked separately under the DACL. | Replacing a manager does not record his phone number in the group object and does not leave an unnoticed change in rights. |
| Computer and OS | `sAMAccountName`, `dNSHostName`, `operatingSystem`, `operatingSystemVersion`, `operatingSystemServicePack`, `location`, `description` and applicable control properties. | The card stores the difference between machine-published data and administrative fields. |
| Printer and shared folder | For the printer, check the location, model, description and queues against the standard. For the folder - `uNCName`, description and keywords. | Two published resources on the same file server are selected and opened separately. |
| Kerberos delegation and mappings | Consider applicable service identifiers, service allowlist, account masks, and individual certificate mappings. Store values ​​owned by other components. | When changing one allowed service, unmodified entries and extraneous SPNs remain the same. |
| Security Dialog | Owner, DACL and SACL are independent parts of `nTSecurityDescriptor`. The visible set of rights depends on the object type, schema, and operator context. | Failure to read an audit does not clear the SACL when saving permission changes. |

## 5. Extended properties, rights and delegation

| ID | Attribute Editor | Minimum acceptance |
|---|---|---|
| ATT-01 | Retrieve names, localized signatures, syntax, restrictions, unambiguity, applicability, and service attributes from a schema. For properties, distinguish between unset, unanswered, limited access, and not applicable as much as the server allows. | If the server does not allow you to distinguish the absence of a right from an empty field, an undefined status is shown. Blind value replacement is excluded. |
| ATT-02 | Editors for strings, numbers and large integers, boolean, DN and links, UTC/Generalized Time and FILETIME, GUID/SID, bytes, enumerations and multi-valued fields. For binary formats, a representation with an explicit input format and length check. | Tested "never", zero, limit value, empty field, binary value and RU/EN time conversion. |
| ATT-03 | Add, remove a single value, clear an entire attribute, apply or cancel. Process computed attributes, backlinks, system and sensitive values ​​according to AD and product policy. | An attempt to write directReports does not work like a regular write. Hidden passwords/keys are not uploaded through the universal editor. |
| ATT-04 | Defined only, required/optional, read-only, system/calculated and other reference switches. The technical name is always searchable. | The set and value of the selected attribute are comparable to ADUC after the update. The schema extension is pulled up based on an explicit update. |
| ATT-05 | Object: class, canonical name, creation/modification time, information and protection against accidental deletion. For a general technical card - DN, GUID and SID, if any. | When switching protection, extraneous ACEs are preserved and the necessary rights on the affected objects are respected. |

| ID | Security and Delegation of Control | Minimum acceptance |
|---|---|---|
| ACL-01 | Display owner, DACL, explicit and inheritable entries, subject and SID, enable/disable, scope, inheritance source, flags and class/property GUID. The found GUIDs are compared with the scheme and Extended Rights. | Unknown SID/GUID is displayed as ID. An unavailable SACL is not treated as empty. |
| ACL-02 | Editing owner and permissions, adding/removing ACEs, standard, extended, object- and attribute-specific rights, property sets, validated writes, control access rights. Request and record only the target part of the security descriptor. | After changing one right, the remaining parts of the descriptor, flags, and unknown ACEs are semantically preserved. A handle that is not write-safe is opened read-only with an explanation. |
| ACL-03 | Enable and disable inheritance, convert inherited permissions to explicit or delete by choice, propagate to descendants where the standard suggests it. | For the test OU, child user and child OU, the source, flags and resulting action are reconciled. Protected objects are not accepted as ordinary heirs. |
| ACL-04 | Audit (SACL), success/failure, subject, operations and scope. Treat read and write audit privileges separately from read and change DACLs. | The operator can change the allowed DACL if the SACL is inaccessible, which remains the same after the operation. |
| ACL-05 | Effective Access: account selection, calculation with standard-equivalent semantics, nested groups and object rights; display calculation restrictions if the context is incomplete. | Compare with Windows for Owner, Nested Group, Explicit Deny, and Delegated Rights. An unverified calculation will not be issued for permission granted. |
| ACL-06 | Delegation wizard for a domain/OU: multiple recipients, standard templates for managing users, resetting passwords, reading information, changing group composition, joining computers, managing GPO links, RSoP and inetOrgPerson according to the standard. | Help desk performs the selected operation on the child of its OU. Failure outside OU confirmed. |
| ACL-07 | Custom Wizard Task: Scope, Object Types, Create/Delete, General Rights, Property Rights, and Extended Rights. Show recipients, scope, and ACL changes before applying. | After the master, specific ACEs on the parent and effective action on the child are checked. Rerunning does not propagate equivalent entries. |
| ACL-08 | Take into account protected principals, built-in group restrictions, AdminSDHolder/SDProp and unavailability of some data. The final decision on recording always rests with the DC. | UI reports failure or actual protection status. Does not silently modify AdminSDHolder or bypass restrictions. |

## 6. Domain, controllers and plug-ins

| ID | Commitment | Minimum acceptance |
|---|---|---|
| DOM-01 | Domain properties, DNS/NetBIOS identification, DFL/FFL and properties, pages, wizards and root extensions by reference. Changing the domain and controller is possible before performing the operation. | When you open a child domain, its parameters and current DC are shown. |
| DOM-02 | View the owners of three domain FSMOs and routine transfer of RID Master, PDC Emulator and Infrastructure Master. Check current owner, target writable DC domain and confirmation. | On a disposable stand, the transmission of each role is verified with an independent tool. The owner's unavailability does not switch the operation to a forced takeover. |
| DOM-03 | Increase the domain functional level when the command is present in the profile. Show the current and acceptable level, verifiable prerequisites, scope and return restrictions. | A compatible stand allows modification, an incompatible one rejects it. Promoting forest levels and changing forest roles are not included in this command. |
| DOM-04 | Policy/RSoP Transitions: Planning/Logging actions and available GPO link tabs or commands are rendered in the context where the reference and installed components provide them. | The tool gets a specific object and mode. The missing component is diagnosed. The GPO's own editor is not included in the scope of these actions. |
| DOM-05 | Removing a permanently retired DC is a separate metadata cleanup script with a platform-prescribed mechanism, partner selection, GC/role checking, and precise confirmation. | In an isolated forest, account and controller metadata are mapped. Normal deletion of an LDAP object does not count. |
| ROD-01 | Preliminary creation of an RODC account in Domain Controllers, selection of site, options and delegated administrator within the regular master. | The pre-created account was recognized by the standard RODC installation wizard. Installing the server role remains an external operation. |
| ROD-02 | Password Replication Policy (PRP): Caching enable/disable, available subjects, cached and authenticated accounts, resulting policy. | The result and reason are reproduced for the allowed and prohibited user. The listing contains identifiers, not secrets. |
| ROD-03 | Pre-population of the cache using the standard mechanism, viewing applicable Password Replication information from the account side and delegated administration of a specific RODC. | The requested action takes place only for a valid subject. Errors in rights, policy and communication with writable DC are distinguishable. |
| ROD-04 | When decommissioning RODCs, support branches of the reference master, including a list of affected accounts, exports, and explicitly selected actions for them when the master prompts it. | Check on a consumable stand with synthetic subjects. The results for the RODC object and the affected accounts are separate. |

| ID | Profile E extensions and compatibility | Minimum acceptance |
|---|---|---|
| EXT-01 | Inventory displaySpecifiers, locale, registration and version of required snap-ins/COM components on Windows, context menus, wizards, tabs, icons and object names. | Two machines with the same domain and a different set of extensions give an understandable difference in statements. |
| EXT-02 | For each required extension, select an implementation: your own equivalent function or a proven system adapter. The Windows option isolates external component failures. An untrusted component is not automatically launched based on directory metadata. | An unknown or crashed extension does not break the window and basic operations. Publisher, version, platforms and status are indicated. |
| EXT-03 | Windows LAPS: computer tab for allowed operators, current admin account, view/copy password by explicit action, expiration time, set time or immediate expiration. Take into account the encrypted version and decryption rights. Legacy LAPS is inventoried separately. | Compare read, fail and change deadline with Windows LAPS UI. The term change is separated from the actual rotation by the client. The secret is not included in logs, exports, or the general search card. |
| EXT-04 | BitLocker Recovery Password Viewer: select a computer, its recovery records with identifiers, search by the first eight characters of the Password ID in the available forest and show the allowed record. | Multiple entries for machine, ambiguous match, different domain, and delegated operator failure verified. The key is revealed only by explicit action. |
| EXT-05 | Inventory user taskpads, additional node/namespace/toolbar, corporate commands, Exchange pages and other installed extensions. For each, assign the equivalent of a working script, including arguments, selection context, and privileges. | The customer's working set has been completely completed. The very fact of detecting a DLL, displaying raw attributes, or a shortcut to dsa.msc does not close the line. |
| EXT-06 | For Fedora, set the status of each extension script. An equivalent native interface is possible. An external service/Windows host is only allowed as a consistent profile option describing dependency, trust, and denial. | If there is no dependency, the exact cause is shown. The Windows result is never automatically transferred to the Linux output. |

## 7. Architectural requirements

The preferred option for the current project is a Rust/Slint desktop client with direct connection in the operator context. A persistent service with domain authority is not required for the basic profile. The module names below indicate responsibility and do not require a separate crate for each line.

| Border | Responsibility and contract |
|---|---|
| Slint and View Controllers | Tree, list, search, selection dialogs, cards, preview, progress and result. Display real capabilities and data. Network and blocking system calls are executed outside the GUI thread. A late response from the previous session is discarded. |
| Rust Application Scripts | Each command receives a session ID, a target GUID, an intent, and an expected initial state. Specifies the desired DC, validates the available premises, performs the operation and returns a confirmed result or a specific uncertainty. |
| Catalog model | Forest/domain context, GUID, SID, DN/RDN, class, attribute syntax, read version, membership associations, rights and capability. Object references are stored with the directory scope. Distinguish between empty, unavailable, partial and stale value. |
| Access providers | LDAP/GC for standard operations. For actions with separate semantics, a documented system or protocol mechanism verified against ADUC. For example, Reset Computer, PRP, FSMO, and metadata cleanup receive explicit provider operations. |
| Platform components | Windows - system authentication mechanism, certificates, optional Authz/ADSI and isolated adapter. Fedora - GSSAPI/Kerberos, CA trusted, system storage with save enabled. The choice of libraries is determined by M1 experiments. |
| Local data | Versified profiles, view settings, saved queries, optional diagnostic log. Separation by user and domain, atomic replacement of settings, migration during update. |
| Recording model | One LDAP modification combines compatible changes to a single object, where permitted. Several steps have a status log without secrets. Membership is updated by adding/removing specific connections. Bulk change does not promise an overall transaction. |

## 8. Non-functional requirements and operation

| ID | Requirement | Threshold or result to be checked |
|---|---|---|
| OPS-01 | Show active identity and purpose before recording. For deletion, computer reset, bulk edit, ACL, roles and DFL show consequences and confirmation. Minor edits are saved using Apply/OK with errors shown at the field level. | Confirmation is linked to the generated transaction. Changing the allocation, domain, or session invalidates the old intent. |
| OPS-02 | After recording, check the result on the same DC when the state is readable. Distinguish between server accepted, read accepted, rejected, partially completed, and unknown. Consider replication latency. | Loss of an answer and conflict are resolved by rereading; For a password, the fact of acceptance is not replaced by reading the password or a test login. |
| OPS-03 | Use server-supported prerequisites, atomic add/remove, or equivalent checks before conflicting entries. USN can only be compared in the context of one DC. In the absence of an atomic mechanism, document the race window and block unsafe replacement of an entire set. | Two administrators change the same and different attributes, member list and DACL. The remaining constraints are reproducible. |
| OPS-04 | Maintain local activity log: UTC time, operator, target DC, object GUID, activity type, activity ID, status and safe error code. Access, retention, and export are determined by organizational policy. | The local operation is matched with events on the DC by time, DC, subject and object when domain auditing is enabled. DC events are not expected to have the same correlation ID. |
| OPS-05 | Hide user passwords, LAPS, BitLocker, tokens and sensitive attributes in logs, telemetry, diagnostics, export and cache. Copying the secret is configured by policy, clearing the buffer's own value is set by a timeout, if it is still there. | Test secret tokens are missing from all standard output files. The UI warns if an external buffer manager may save a copy. |
| OPS-06 | Diagnostics of DNS/KDC/TLS, signing/CBT, connection to DC/GC, LDAP errors, size restrictions, ACL failure, password policy, network disconnection. Display a clear Russian message, machine code and a specific elimination step. | You can distinguish between invalid base, missing object, access denied, missing component, and incomplete read. Details are suitable for Service Desk. |
| OPS-07 | Delivery for Windows - signed package with silent installation/update/removal, support for deployment via MECM and version detection. For Fedora, a signed RPM, a list of dependencies, and a standalone closed-loop kit. No external telemetry by default. | Clean stations perform installation, upgrading from a previous version, downgrading to a compatible version, and uninstalling. Profiles are saved according to a documented policy; AD objects are not modified by the installer. |
| QLT-01 | Slint responsiveness and cancellation of long reads. The proposed stand is 4 vCPUs, 8 GB RAM, SSD, RTT to DC ≤20 ms, warmed up DNS/ticket, 100 thousand objects. The results of a cold start should be measured separately. | p95 to first directory screen ≤3 s after session establishment; first page of OU/indexed query ≤2 s; UI response to cancellation ≤250 ms. Measured for 30 runs of each scenario and OS, with page size published. |
| QLT-02 | With 10 thousand objects in the OU, 5,001 group members, tree depth of 20 and 100 thousand search results, use lazy loading and limited parallelism. At RTT 150ms, show progress and allow cancellation. | No silent truncation and UI freezing. With 10 repeated open/close cycles, the growth of a stable working set after warming up is ≤15%. |
| QLT-03 | Russian interface is required, English is the second reference language. Localize errors, forms and units, preserve technical attribute names. Support HiDPI, light/dark theme and high contrast. | At scales of 100, 150 and 200%, key shapes are available at 1366x768 with scrolling. Long DN and Cyrillic alphabet are copied completely. |
| QLT-04 | Keyboard navigation, visible focus, element labels, reading selection status, errors and confirmations by OS accessibility tools. | On Windows with Narrator and on Fedora with Orca, you can connect, search, open a card, and change a group without a mouse. |
| QLT-05 | Escape user entries separately for LDAP filter and DN. Validate imported XML, old profiles, and extension entries with a size limit. Prevent external XML entities and request content execution. | Checked special characters, large and damaged document. Opening a request does not initiate extraneous network access. |
| QLT-06 | Available dependencies, licenses, package contents (SBOM), signed release origin, reproducible build instructions. Signing keys are separate from the normal build. | Exploitation accepts offline packet, checksums, signature verification, network dependency list and update instruction. |
| QLT-07 | Help in Russian: connection, work actions, rights, group changes, status values, diagnostic messages, replication features, matrix of versions and extensions. | The operator performs standard tasks according to user help; the engineer reproduces the failure according to the maintenance instructions. |
| QLT-08 | Testability: comparison of diffs of attributes, memberships, rights and side effects, independent observer and binding of the result to the Vetka version and stand. | The release includes protocols for functional, negative, load, platform and installation acceptance. |

### Enterprise configuration

The supply describes the allowed connection points, current or explicit account mode, TLS trust sources, cache and secrets policies, extension profile, local logging level and duration. For managed clients, the location, priority of machine and user settings, and secure behavior when the profile is unavailable are documented. The trust certificate and domain parameters are distributed using standard means of the organization.

Network Passport lists dependencies by scenario: DNS and Kerberos for discovery and login; LDAP/LDAPS for calls to DC; GC for forest search; SMB, RPC and platform mechanisms only for functions that require them. For each connection, specify the direction, endpoint name, security method, and mandatory flag. Check: if SMB is unavailable, the card from AD opens, and the action with UNC returns its own error. Additional ports are checked separately for applicable controls [18].

Launch Compatibility Requirements: Inventory administrative shortcuts and saved consoles that pass a domain, DC, port, or specific area. Provide a documented way to open the corresponding Vetka context without passing the password on the command line. If the reference profile is used to view a mounted snapshot of the directory, provide an explicit connection to the specified endpoint in read mode, noticeably different from the live domain, and check that it is not writeable.

## 9. Mandatory acceptance program

Two equivalent sets of synthetic objects or two clones from the same starting point. Same roles, build, settings and selected DC. The first pass is ADUC, the second is Vetka. An independent observer reads the state of the directory under an account with the necessary rights (LDAP, Windows tools, or the ActiveDirectory module). Before and after, significant fields, connections and descriptors, visible effects, failure codes and change boundaries are recorded. When comparing different objects, only obviously different GUID/SID, timestamps and replication metadata are normalized. The semantics of ACLs, ordering of significant ACEs, denormalized fields, and binary values ​​are preserved.

Tests T01–T24 are end-to-end sets. They set minimal scenarios. Each individual field/command from REF-02 is accompanied by a positive test and, where applicable, a negative and cancellation test. Each conditional feature is tested on a bench where it is included and on a bench where it is not.

| Set | Check and expected result | Related requirements |
|---|---|---|
| T01 | Pure RSAT and working admin station. Collect a list of commands, pages and extensions. A change in the composition of one station leads to a specific difference in the statement. | REF-01–04, EXT-01 |
| T02 | Windows SSO, Linux with tickets, another account, station outside the domain. Invalid password, expired ticket, incorrect certificate name, mandatory channel protection. Access only in a valid protected context. | SES-01–04, SES-06–07, OPS-05 |
| T03 | Two domains, regular DC, GC and RODC. Find a user of another domain through GC, read the property, write to writable DC. Open another domain while searching - the old answer does not change the screen. | SES-02, SES-05–06, NAV-01–04 |
| T04 | Help desk finds the blocked user, unblocks them, resets the password separately and assigns a shift. The OU outside the delegated limit is rejected. A password prohibited by policy does not leave a false status. | USR-01, USR-03–05, ACL-06, OPS-02 |
| T05 | Create, copy, rename and move user. Check UPN, SAM, SID, transferred fields/groups, flags, hours, address, manager, profile and home directory. | OBJ-01–04, USR-01–07 |
| T06 | Group with 5,001 members, primary and subgroups, members from another domain. Check first and last entries, valid types/scope, concurrent modification and reverse memberships. | GRP-01–05, FND-05, OPS-03 |
| T07 | Add 50 test computers to the assigned AD deployment group. One PC is already a member of it, another has been transferred, one operation is prohibited. Confirm target identity and complete report, original members saved. | GRP-03, GRP-06, OBJ-05, OPS-01–03 |
| T08 | Prepare computer for operator connection, check reuse restrictions, properties, shutdown and reset on test machine, then external Manage transition. | CMP-01–05 |
| T09 | Tree and both view modes. Search in OU/domain/forest, filter with Cyrillic, Saved Queries XML in both directions, setting up columns, exporting and reopening the profile. | NAV-01–06, FND-01–06, QLT-05 |
| T10 | Protected OU with child objects, regular CN container, user class, contact, inetOrgPerson, published folder and printer. Check available wizards and consequences of removal. | OTH-01–05, OBJ-01–03, ATT-05 |
| T11 | Attribute editor: escaped string, empty/inaccessible value, SID/GUID, FILETIME, binary and multi-valued field, backlink and schema-added attribute. | ATT-01–05, QLT-05 |
| T12 | Security: Owner, DACL and SACL, object ACEs, unknown SID, inheritance, Effective Access, four delegation options. Check the descriptor and the actual allowed/prohibited actions. | ACL-01–08, GRP-02, OPS-03 |
| T13 | Dial-in, RDS, COM+, certificates, name mappings and Delegation page. Change one field of each applicable page. The remaining parts of the structure and flags are preserved. | USR-07–09, EXT-01–02 |
| T14 | Change controller, check owners and transfer three domain roles in turn, test valid and invalid DFL elevation in disposable forest. Check the policy commands on the desired target. | DOM-01–04 |
| T15 | Pre-create RODC with a delegated administrator, apply PRP, check allowed and denied accounts, lists and pre-filling. On consumable DCs, check both delete branches and real metadata. | DOM-05, ROD-01–04, CMP-05 |
| T16 | On a PC with an encrypted and ACL-accessible Windows LAPS password, open a tab under two roles. Check expiration and time of next treatment. For BitLocker, check ID search, duplicates and copying of allowed entries. | EXT-03–04, OPS-05 |
| T17 | Add a corporate tab and command for two objects. Experience the required workflow on every stated platform, extension failure, and unknown version. | EXT-01–02, EXT-05–06 |
| T18 | Concurrent edits, loss of response after submission, target renaming, retry, replication delay and revocation of delegated rights in an open card. There is no loss of other changes, extra writes, or false success. | OBJ-05–07, SES-06, OPS-01–03 |
| T19 | Check logs and support. Map password resets and membership changes to available DC events when auditing is configured. Check diagnostic export for missing secret test tokens. | OPS-04–06, QLT-07 |
| T20 | Load stand, cold start, normal and high delay, cancel, long session. The protocol contains p95, versions, data volume and memory consumption. | QLT-01–02, FND-06, GRP-05 |
| T21 | Key tasks in RU/EN, from the keyboard and screen reader, on HiDPI, with a narrow window. Changing the locale does not change the DN, LDAP names and directory values. | QLT-03–04 |
| T22 | Clean and updated Windows/Fedora. Signing, installation, version detection in MECM and via RPM, silent removal and package check-in. The operation reproduces actions without the Internet. | OPS-07, SES-07, QLT-06–08 |
| T23 | Checking cross-domain action, primary group, mixed selection and properties of multiple objects. Invalid combinations and discrepancies between a set of fields give a clear result. | OBJ-05–06, GRP-01–04 |
| T24 | Acceptance at the pilot's workstation. The help desk, workstation administrator, and domain administrator maintain a consistent log of real-world tasks. Each bypass via ADUC is registered with a function and profile. | REF-03–04, QLT-07–08 |

### Release conditions

1. For the specified profile, all applicable REF-02 lines have a "verified" status associated with assembly and proof. The “not applicable” justification is considered by the profile owner. The lack of implementation or the necessary test environment is not such a justification.
2. Basic acceptance passed with normal delegated rights. There is no data loss, undetectable partial writes, secrets exposed, false successes, or unpatched defects blocking the normal script.
3. Passed load, platform and installation tests. The maintenance team received the change log, known limitations, release package, and check-in instructions. Each profile allows its own release decision.
4. AD, support and product owners signed the pilot protocol. Refusal from further use of ADUC in a particular unit is possible after the closure of its mandatory profile E.

## 10. Sources for design and verification

Microsoft describes the behavior of AD DS, snap-ins, and components. Numerical performance budgets, platforms, delivery principles and release criteria in this TOR are Vetka design solutions. The exact assembly of the standard, the list of corporate commands and release dates are determined by M0.

| № | What to check | Primary source |
|---|---|---|
| 1 | ADUC User Commands and Tabs | [Microsoft Learn — Manage user accounts](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/manage-user-accounts-in-windows-server) |
| 2 | Model and scope of groups | [Microsoft Learn — Active Directory security groups](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/manage/understand-security-groups) |
| 3 | Tabs, context menus, localization and wizards | [Microsoft Learn — Display Specifiers](https://learn.microsoft.com/en-us/windows/win32/ad/display-specifiers) |
| 4 | Tool extension mechanisms | [Microsoft Learn — Extending the AD Users and Computers Snap-in](https://learn.microsoft.com/en-us/previous-versions/windows/desktop/mmc/extending-the-active-directory-users-and-computers-snap-in) |
| 5 | Delegation Master and his tasks | [Microsoft Learn — Delegation of Control](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/manage/delegation-control-wizard) |
| 6 | Saved queries and selection of blocked users | [Microsoft Learn — Saved Queries](https://learn.microsoft.com/en-us/troubleshoot/windows-server/windows-security/enumerate-locked-out-user-accounts-saved-queries) |
| 7 | Server search and session capabilities | [Microsoft Learn — RootDSE](https://learn.microsoft.com/en-us/windows/win32/adsi/rootdse) |
| 8 | LDAP and CBT protection | [Microsoft Learn — LDAP signing](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/ldap-signing) · [LDAP channel binding](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/ldap-channel-binding) |
| 9 | Semantics of changing and resetting the password | [Microsoft Open Specifications — unicodePwd](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-adts/6e803168-f140-4d23-b2d3-c3a8ab5917d2) |
| 10 | LDAP Policies and Large Groups | [Microsoft Open Specifications — LDAP Policies](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-adts/3f0137a1-63df-400c-bf97-e1040f055a99) · [Enumerating Groups That Contain Many Members](https://learn.microsoft.com/en-us/windows/win32/ad/enumerating-groups-that-contain-many-members) |
| 11 | Parts of security descriptor and rights assessment | [Microsoft Open Specifications — SD Flags Control](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-adts/932a7a8d-8c93-4448-8093-c79b7d9ba499) · [AuthzAccessCheck](https://learn.microsoft.com/en-us/windows/win32/api/authz/nf-authz-authzaccesscheck) |
| 12 | Join rights and cross-domain moves | [Microsoft Learn — Domain join permissions](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/manage/active-directory-domain-join-permissions) · [Move-ADObject](https://learn.microsoft.com/en-us/powershell/module/activedirectory/move-adobject) |
| 13 | Domain roles and functional levels | [Microsoft Learn — FSMO role owners](https://learn.microsoft.com/en-us/troubleshoot/windows-server/active-directory/find-servers-holding-fsmo-role) · [Raise domain and forest functional levels](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/plan/raise-domain-forest-functional-levels) |
| 14 | Prepare RODC and clean up DC metadata | [Microsoft Learn — RODC installation](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/deploy/rodc/install-a-windows-server-2012-active-directory-read-only-domain-controller--rodc---level-200-) · [Clean up AD DS server metadata](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/deploy/ad-ds-metadata-cleanup) |
| 15 | LAPS and BitLocker special powers | [Microsoft Learn — Windows LAPS UI](https://learn.microsoft.com/en-us/windows-server/identity/laps/laps-management-user-interface) · [BitLocker recovery](https://learn.microsoft.com/en-us/windows/security/operating-system-security/data-protection/bitlocker/recovery-process) |
| 16 | AD audit and recovery via ADAC | [Microsoft Learn — Advanced audit policy](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/plan/security-best-practices/advanced-audit-policy-configuration) · [Active Directory Recycle Bin](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/get-started/adac/active-directory-recycle-bin) |
| 17 | Bindings of card fields to catalog objects and attributes | [Microsoft Learn — Mappings for the Active Directory Users and Computers Snap-in](https://learn.microsoft.com/en-us/windows/win32/ad/mappings-for-the-active-directory-users-and-computers-snap-in) |
| 18 | Checking network dependencies and ports of Windows services | [Microsoft Learn — Service overview and network port requirements](https://learn.microsoft.com/en-us/troubleshoot/windows-server/networking/service-overview-and-network-port-requirements) |
