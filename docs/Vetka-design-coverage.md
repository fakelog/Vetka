# Vetka - catalog design sheet

Working file - [Vetka-directory.figcraft](Vetka-directory.figcraft). Start page **Navigator Vetka**, frame **6733**. The main directory screen is **Session and directory / 4667**. The number of frames describes the composition of the document. Acceptance is tied to specific actions, roles and results.

## Quick jump to FND-05

In the navigator, click **Select manager**. From Anna Belyaeva's draft (798), open the name selection (842) and click **Check names**. On the **Search and Select / 868** screen, select Peter from the child domain. In the card **899** the selected manager and the previously entered department are visible. Pavel's branch returns to card **946**.

## Checking six routes

Directed transitions in the saved document have been checked. For deleting, the binding of the Delete key was checked separately. The results in the cards are demo data. Live AD, RSAT parity, and write execution are verified during the implementation phase.

| Route | Frame ID sequence |
|---|---|
| SAP and membership | 6733 → 435 → 560 → 585 → 625 → 687 → 719 → 748 → 774 |
| Leader selection | 6733 → 798 → 842 → 868 → 899 → 993 |
| Global catalog | 6733 → 525 → 1011 → 1039 → 1062 |
| Bulk delete | 6733 → 1080 → 6808 → 1129 → 1161 → 1185 → 1129 → 1185 → 1211 → 6838 |
| Delegation boundary | 6733 → 1471 → 1516 → 1567 → 1593 → 1612 → 1637 → 1654 |
| Class from LDAP schema | 6733 → 2026 → 1952 → 2072 → 2098 → 2124 → 2152 → 2175 → 2198 |

## Dimensions and windows

The shell of the source directory is 1245x813. Compact directory and control options for name, properties, access, group and LDAP are designed for 700x490. When the window is minimized, the bottom action bar is anchored to the bottom border, the middle area allows vertical scrolling. For individual properties windows, returning to draft and selecting another domain are shown as separate states. True window focus, machine accessibility, and OS scaling require testing in Slint.

## Statement of requirements

Profile designations: W - standard ADUC, E - organization extensions, LDAP - universal client. Fedora KDE and Windows are verification platforms. Identifiers T01–T24 are listed separately at the end. If a requirement shows part of the options, the link confirms only the displayed state.


### Standard

| ID | Profile | Class | Role and conditions | Home | Action | Expected result | FigCraft Page and ID | Test method | Status |
|---|---|---|---|---|---|---|---|---|---|
| REF-01 | W / E | Standard | Standard owner | Profile acceptance | Remove the standard passport. Capture client assemblies, RSAT and DC, language, DFL/FFL, schema version, components, extensions and enterprise console templates. | Stored reproducible clean station and organization station configurations with date and owner. | — | Stored reproducible clean station and organization station configurations with date and owner. | Verification beyond prototype |
| REF-02 | W / E | Standard | Standard owner | Profile acceptance | Bypass the menu of root, domain, container, each object type, Find results, saved query, single and mixed selection, regular and Advanced Features. Clear all tabs, fields, wizards, menu/panel/context commands and associated external actions. | Each item, including those that are not available in this context, is assigned a separate line, a reason for visibility and a reproducible fixture. | — | Each item, including those that are not available in this context, is assigned a separate line, a reason for visibility and a reproducible fixture. | Verification beyond prototype |
| REF-03 | W / E | Standard | Standard owner | Profile acceptance | For a row, record profile, build, UI class and path, preconditions, role, command, input, expected result/error, side effects, requirement and test IDs, implementation, status and proof. | Acceptable statuses are “for review”, “blank”, “implemented”, “verified”, “not applicable” with reason. Only "checked" closes the applicable line. | — | Acceptable statuses are “for review”, “blank”, “implemented”, “verified”, “not applicable” with reason. Only "checked" closes the applicable line. | Verification beyond prototype |
| REF-04 | W / E | Standard | Standard owner | Profile acceptance | When changing RSAT, extension or scheme, compare statements. Changes in versions, scope or status are signed by the product owner and AD administrator. | The new applicable row gets the job and blocks the parity statement for the changed profile until tested. | — | The new applicable row gets the job and blocks the parity statement for the changed profile until tested. | Verification beyond prototype |

### Session

| ID | Profile | Class | Role and conditions | Home | Action | Expected result | FigCraft Page and ID | Test method | Status |
|---|---|---|---|---|---|---|---|---|---|
| SES-01 | W | Session | Domain operator | Connect to directory | Auto-detection of a domain and a suitable DC taking into account the site, manual entry of the DNS domain and FQDN of the controller, list and change of DC/domain. Show actual DC, domain, forest, user and connection destination. | Auto-selection, remote site, manual connection and inaccessible DC give an unambiguous result. | 271/297 · 271/318 · 271/400 · 274/3803 · 271/5463 · 271/5497 · 271/5740 | Check the status shown. Then auto-selection, remote site, manual connection and inaccessible DC give an unambiguous result. | There is a layout |
| SES-02 | W | Session | Domain operator | Change controller | When connecting, read RootDSE, naming contexts, schema, supported functions/controls and DC role properties. Distinguish between writable DC, RODC and GC, support multiple domains of one forest and explicit connection to another forest. | Domain switching resets inappropriate links and does not carry over the results, secrets, or rights of another session. | 271/400 · 271/1403 · 275/1913 · 275/5521 | Check the status shown. Domain switching then resets the inappropriate links and does not carry over the results, secrets, or rights of the other session. | There is a layout |
| SES-03 | W | Session | Domain operator | Connect to directory | SSO of the current Windows user via system context and Kerberos on Linux via user ticket. For an explicit account, support UPN, and on Windows also DOMAIN\\user. Provide a workstation outside the domain with the correct DNS, time and CA trust. | Success, expired ticket, invalid details, unavailable KDC and selected mechanism prohibited are distinguished without revealing secrets. | 271/297 · 271/318 · 271/352 · 271/375 · 271/1449 · 271/5463 · 271/5480 · 271/5740 · 271/6934 | Check the status shown. Then success, expired ticket, invalid details, unavailable KDC and selected mechanism ban are distinguished without revealing secrets. | There is a layout |
| SES-04 | W | Session | Domain operator | Connection interrupted | Support secure LDAP with Kerberos/SASL and required signing/sealing or TLS (LDAPS/StartTLS) with name and chain checking by policy. Support channel binding where applicable and required. | A stand with mandatory signing and CBT takes place for the declared combinations. An invalid certificate, an untrusted certificate authority, and an inability to negotiate security result in a failure, with no hidden weakness. | 271/375 · 271/5480 · 271/6934 | Check the status shown. Then a stand with mandatory signing and CBT passes for the declared combinations. An invalid certificate, an untrusted certificate authority, and an inability to negotiate security result in a failure, with no hidden weakness. | There is a layout |
| SES-05 | W | Session | Domain operator | Search by forest | To search through the forest, use GC taking into account a set of replicated attributes. Receive the full card and changes through the DC of the corresponding domain. Limit referrals to permitted purposes and context. | The object was found in the child domain, the attribute missing in the GC was read. Editing is done on the specified writable DC. | 272/1011 · 273/1039 · 273/1062 | Check the status shown. Then the object is found in the child domain, the attribute missing in the GC is read. Editing is done on the specified writable DC. | There is a layout |
| SES-06 | W | Session | Domain operator | Select controller for recording | Reconnect, cancel, time out, ticket update and change user. When switching from RODC/GC to writable DC, show the target in advance. | Disconnection before sending and after sending are distinguishable. A recording with an unknown outcome is not automatically repeated. | 271/1403 · 271/1426 · 271/1449 | Check the status shown. Then the shutdown before sending and after sending is distinguishable. A recording with an unknown outcome is not automatically repeated. | There is a layout |
| SES-07 | W | Session | Domain operator | Connect to directory | Connection profiles contain valid settings without a password. The default is to use SSO or an in-memory secret for the duration of the session. Persistent storage is only allowed under organizational policy and through system storage. | Exit clears the session state. The connection history and configuration files do not contain details. | 271/297 · 271/5497 | Check the status shown. Exit then clears the session state. The connection history and configuration files do not contain details. | There is a layout |

### Catalog objects

| ID | Profile | Class | Role and conditions | Home | Action | Expected result | FigCraft Page and ID | Test method | Status |
|---|---|---|---|---|---|---|---|---|---|
| NAV-01 | W | Catalog objects | Operator according to rights | Computers | Domain and OU tree, standard containers Users, Computers, Builtin, Domain Controllers and other actually existing nodes. Define standard locations through the directory, including redirected containers. | Renamed OU, delegated branch, system and empty container are displayed according to rights and mode. | 271/1080 · 271/1345 · 271/4667 · 271/6865 · 271/6893 | Check the status shown. Then the renamed OU, delegated branch, system and empty container are displayed according to the rights and mode. | There is a layout |
| NAV-02 | W | Catalog objects | Operator according to rights | Catalog view | Normal and advanced view, showing users, contacts, groups and computers as containers when configured accordingly. Consider System, LostAndFound, ForeignSecurityPrincipals, Managed Service Accounts and child objects. | Switching view maintains selection by GUID and shows applicable tabs and children. | 271/1307 · 271/1345 | Check the status shown. Switching view then maintains the selection by GUID and shows applicable tabs and children. | There is a layout · Visibility conditions for each tab and types of child objects. |
| NAV-03 | W | Catalog objects | Operator according to rights | Catalog view | List of objects with name, type, description and selectable columns, sorting, current view filter, standard display modes. Maintain visible columns, width and order. | The view filter, subtree search and OU selection give expectedly different sets. | 271/1307 · 272/4400 · 271/6865 · 271/6917 | Check the status shown. Then the view filter, subtree search, and OU selection yield expectedly different sets. | There is a layout |
| NAV-04 | W | Catalog objects | Operator according to rights | Computers | Refresh, Back/Forward, Up, Move to Parent from Result, Open Properties, Context Menu, Action Menu, Keyboard and Multi-Select. | One action from Tree, Table, Find and Saved Query affects the same GUID. | 271/1080 · 271/1129 · 271/1161 · 271/1185 · 271/4667 · 273/5192 · 271/6808 · 271/6838 · 271/6964 · 271/6985 · 271/7015 | Check the status shown. Then one action from Tree, Table, Find and Saved Query affects the same GUID. | There is a layout |
| NAV-05 | W | Catalog objects | Operator according to rights | Export list | Exports a list with the columns and order of the current view, compatible with consistent Export List formats. Explicitly indicate a filtered, selected, or incomplete set. | A file with Cyrillic alphabet, delimiters and hyphens is read correctly. Formula-like values ​​are safe in table format. | 271/1377 | Check the status shown. Then the file with Cyrillic alphabet, delimiters and hyphens is read correctly. Formula-like values ​​are safe in table format. | There is a layout |
| NAV-06 | W | Catalog objects | Operator according to rights | Connect to directory | Save profile, view preferences, queries and layout between launches. Enterprise MMC views, taskpads and favorites inventory by EXT-05. | Two users of one station have independent status. Changing a domain does not trigger a request to the previous domain. | 271/297 · 271/1307 | Check the status shown. Then two users of the same station have an independent state. Changing a domain does not trigger a request to the previous domain. | There is a layout |

### Search objects

| ID | Profile | Class | Role and conditions | Home | Action | Expected result | FigCraft Page and ID | Test method | Status |
|---|---|---|---|---|---|---|---|---|---|
| FND-01 | W | Search objects | Operator according to rights | Edit request | Search by OU, domain and entire directory, selecting the base / one level / subtree area according to applicability. Typical benchmark categories are Users, Contacts, Groups, Computers, Printers, Public Folders, OUs, and General Queries. | For one name in different OUs, separate lines with type and path are shown. | 272/466 · 272/525 · 272/1011 · 275/2254 · 272/4400 · 271/6917 | Check the status shown. Then, for the same name in different OUs, separate lines with type and path are shown. | There is a layout |
| FND-02 | W | Search objects | Operator according to rights | Edit request | Simple search, field criteria, advanced constructor and custom LDAP filter. Support presence, equality, prefix, AND/OR/NOT filters and available server-side matching rules. | Values ​​with Cyrillic, parentheses, asterisk and backslash are correctly separated by the filter syntax. The filter error does not reset the previous output without explanation. | 272/466 · 272/525 · 275/2254 | Check the status shown. Then values ​​with Cyrillic, brackets, asterisk and backslash are correctly separated by the filter syntax. The filter error does not reset the previous output without explanation. | There is a layout · Separate options for nested AND/OR/NOT and server-side matching rules. |
| FND-03 | W | Search objects | Operator according to rights | Typical queries | Typical queries, including disabled and blocked accounts. For time criteria, show the source, units, and precision limits of the replicated values. | Boundary dates, unspecified value and miscellaneous DC information give an explainable result tested against a standard. | 272/8100 · 272/8113 · 272/8124 · 272/8135 | Check the status shown. Then the boundary dates, unspecified value and various DC information give an explainable result tested against the standard. | There is a layout |
| FND-04 | W | Search objects | Operator according to rights | Saved queries | Virtual node of saved queries, folders, create, edit, move, rename, delete, restart. Import/export XML ADUC request in both directions. | The real ADUC file is opened in Vetka, the export is returned to ADUC with the same base, area, filter and result. An unsupported field is reported before being rewritten. | 272/435 · 272/497 · 272/560 · 272/5342 · 272/5369 · 272/5389 · 272/5406 · 272/5426 | Check the status shown. The actual ADUC file is then opened in Vetka, the export is returned to ADUC with the same base, scope, filter and result. An unsupported field is reported before being rewritten. | There is a layout |
| FND-05 | W | Search objects | Operator according to rights | Select computers | Dialog for selecting objects for Members, Member Of, Managed By, Manager, ACL and masters. Locations, Object Types, Check Names, advanced search, ambiguity, single/multiple selection. | Namesakes, matching short names in domains and unavailable principals are not replaced as the first result. | 272/687 · 273/798 · 272/842 · 272/868 · 273/899 · 273/946 · 274/1491 · 273/2863 · 272/5581 · 273/5612 · 273/7080 · 273/7200 · 273/7220 | Check the status shown. Then namesakes, matching short names in domains, and unavailable principals are not replaced as the first result. | There is a layout · Dynamic input of arbitrary names and actual return of focus are checked in Slint. |
| FND-06 | W | Search objects | Operator according to rights | LDAP Search Results | Page-by-page display, explicit size/time/admin limits, cancellation, partial result and return to the selected object. | On a sample of more than 1,000 objects, the list is not silently cut off; when stopped, the counter indicates the actual number received. | 275/2286 · 275/2312 · 272/4380 · 272/5443 | Check the status shown. Then, on a sample of more than 1,000 objects, the list is not silently trimmed; when stopped, the counter indicates the actual number received. | There is a layout |

### AD Objects

| ID | Profile | Class | Role and conditions | Home | Action | Expected result | FigCraft Page and ID | Test method | Status |
|---|---|---|---|---|---|---|---|---|---|
| OBJ-01 | W | AD Objects | Operator according to rights | Create labAsset record | The creation wizard opens for allowed child classes. Check required fields, name rules, DN/RDN, conflicts, uniqueness to the extent that the server provides it. | Cyrillic, comma, leading/ending space and matching RDN are handled correctly. Client verification does not replace the DC decision. | 275/2072 · 275/2098 · 273/3172 · 273/3205 · 273/3265 · 273/3291 · 273/3332 · 273/3355 · 273/3381 · 271/6964 | Check the status shown. Then Cyrillic, comma, leading/ending space and matching RDN are processed correctly. Client verification does not replace the DC decision. | There is a layout |
| OBJ-02 | W | AD Objects | Operator according to rights | Properties of Anna Belyaeva | Properties, Apply/OK/Cancel, view unsaved fields, rename and move. Within a domain, support Move, drag and drop, and standard buffer operations. | When changing the DN, the identity by GUID is maintained. Fields and attributes not associated with the action do not change. | 273/993 · 275/2368 · 273/3535 · 273/3561 · 273/3584 · 273/4952 · 273/4978 · 273/5077 · 273/5095 · 273/5120 | Check the status shown. Then, when changing the DN, the identity by GUID is maintained. Fields and attributes not associated with the action do not change. | There is a layout |
| OBJ-03 | W | AD Objects | Operator according to rights | Two computers selected | Deleting a sheet and separately deleting an object with children. Show target DN and reach score by visibility, rights, barriers and consequences. Separately treat protection against accidental deletion. | The operation stops on the protected OU. An incomplete count of children was noted. Removing protection is a separate permitted action. | 271/1129 · 271/1161 · 271/1185 · 271/1211 · 275/2409 · 273/3040 · 273/4996 · 273/5016 · 273/5039 · 273/5059 · 271/6808 · 271/6838 | Check the status shown. Then the operation stops on the protected OU. An incomplete count of children was noted. Removing protection is a separate permitted action. | There is a layout |
| OBJ-04 | W | AD Objects | Operator according to rights | Copy user | Copy the user template and other Copy options only for the corresponding classes. The list of transferred attributes and membership should be checked against the standard, taking into account the scheme. | A new independent principal has been created with a new SID/GUID and a separate password. The copy does not receive secrets or unverified rights from the source. | 273/3306 | Check the status shown. Then a new independent principal is created with a new SID/GUID and a separate password. The copy does not receive secrets or unverified rights from the source. | There is a layout |
| OBJ-05 | W | AD Objects | Operator according to rights | Properties of multiple objects | Group operations and property pages for multiple selection. For mixed values, show “different values”, record only explicitly selected fields. | A mixed set of classes receive applicable commands. The GUID report differentiates between changed, skipped, rejected, and unknown outcome. | 271/1235 · 271/1260 · 271/1289 · 273/5192 · 273/5218 | Check the status shown. The mixed set of classes are then given the applicable commands. The GUID report differentiates between changed, skipped, rejected, and unknown outcome. | There is a layout |
| OBJ-06 | W | AD Objects | Operator according to rights | Moving objects | Set boundaries for cross-domain actions. To move within a forest, if it is in the target profile, consider the type, authority, restrictions, and RID Master of both domains. | Separate check on two domains. The operation is not simulated by the create copy/delete source pair. | 273/3535 · 273/3561 · 273/3602 | Check the status shown. Then a separate check on two domains. The operation is not simulated by the create copy/delete source pair. | There is a layout · Composition of applicable cross-domain movements by class and profile capabilities. |
| OBJ-07 | W | AD Objects | Operator according to rights | Object modified by another operator | The editor resolves the conflict between external change and name/parent change at runtime. Updates the card, shows the affected fields, and offers to reapply only them. | Parallel editing of description and membership is not lost. A disappeared object is not replaced by another object with the same DN. | 273/3623 · 273/5120 | Check the status shown. Then parallel editing of description and membership is not lost. A disappeared object is not replaced by another object with the same DN. | There is a layout |

### User

| ID | Profile | Class | Role and conditions | Home | Action | Expected result | FigCraft Page and ID | Test method | Status |
|---|---|---|---|---|---|---|---|---|---|
| USR-01 | W | User | Delegated operator | Properties of Anna Belyaeva | New user, copy, rename, disable/enable, delete. To create - first name, initials, last name, display name, UPN and suffix, sAMAccountName, initial password and available flags. | If the password is rejected after creation, the object remains in a secure defined state, the GUID is specified, and completion of the operation is available. | 273/2466 · 273/3172 · 273/3205 · 273/3240 · 273/3265 · 273/3291 · 273/3306 · 273/4952 · 273/4978 · 273/5140 · 273/5160 · 273/5177 · 271/6985 | Check the status shown. Then, if the password is rejected after creation, the object remains in a secure defined state, the GUID is specified, and the operation can be completed. | There is a layout |
| USR-02 | W | User | Delegated operator | Properties of Anna Belyaeva | General, Address, Telephones and Organization pages. Support primary and secondary values, office, email/web addresses, country, phone numbers, notes, position, department, company, manager and direct reports. | The manager change is checked through manager and the reverse representation directReports. Changing the country consistently changes the associated fields according to the standard. | 273/798 · 273/899 · 273/946 · 273/2466 · 273/2520 · 273/2552 · 273/5612 | Check the status shown. The manager change is then checked through manager and the reverse view directReports. Changing the country consistently changes the associated fields according to the standard. | There is a layout |
| USR-03 | W | User | Delegated operator | Account | Account - login name and suffixes, legacy name, expiration date, workstations, allowed hours grid and its time zone. | Date transition, never mode, local time and time zones checked by reverse opening in ADUC. | 273/2590 · 273/2624 · 273/2659 | Check the status shown. Then the date transition, never mode, local time and time zones are checked by reverse opening in ADUC. | There is a layout · The weekly grid is shown. Test the interactive range selection and time zone change in the implementation. |
| USR-04 | W | User | Delegated operator | Account | All Account checkboxes of this standard: mandatory password change, prohibition of change, permanent password, smart card, sensitivity to delegation, encryption support and other visible parameters. Distinguish between attributes, flag masks, and ACL rights. | Only the target flag or ACE is changed. “User cannot change password” is checked against ACL. Incompatible options have an understandable error. | 273/2590 · 273/2684 | Check the status shown. Then only the target flag or ACE is changed. “User cannot change password” is checked against ACL. Incompatible options have an understandable error. | There is a layout |
| USR-05 | W | User | Delegated operator | Rights delegated | Reset the password by the administrator, require a change at the next login, unlock separately or as part of an allowed action. Comply with the actual password policy, including the resulting user policy. | Two different delegations produce different results. A rejected password or unlock failure is not shown as a complete success. | 274/1593 · 274/1612 · 274/1637 · 274/1654 · 273/4935 · 273/5307 · 273/5327 | Check the status shown. Then two different delegations produce different results. A rejected password or unlock failure is not shown as a complete success. | There is a layout |
| USR-06 | W | User | Delegated operator | User Profile | Profile: profile, login script, local home directory or disk and UNC. Compare actions on the shared folder and its ACL with the standard, if the master performs them. | The SMB access error and the result of writing the attribute to AD are visible separately. Existing permissions are not overwritten without appropriate action. | 273/2712 | Check the status shown. Then the SMB access error and the result of writing the attribute to AD are visible separately. Existing permissions are not overwritten without appropriate action. | There is a layout |
| USR-07 | W | User | Delegated operator | Group memberships | Member Of, Primary Group, Object Details, Object/Security/Attribute Editor, Published Certificates and applicable name/certificate mappings. Consider the conditions for the appearance of each tab and command. | Check allowed operations for viewing, adding, exporting and deleting a certificate against the standard and the equivalence of the stored values. | 273/2741 · 273/2769 · 273/3652 · 273/3676 | Check the status shown. Then check the allowed operations of viewing, adding, exporting and deleting a certificate against the standard and the equivalence of the stored values. | There is a layout |
| USR-08 | W | User | Delegated operator | Additional user pages | Specialized reference pages: Dial-in/NPS, RDS profile, Environment, Sessions, Remote Control, COM+, Password Replication. Personal Virtual Desktop, UNIX Attributes and other installed pages - according to the list of components. | Separate fixture for each accessible page. For compound settings, changing one field preserves the rest, including unfamiliar parts of the value. | 273/3652 · 273/3698 · 273/3720 | Check the status shown. Then there is a separate fixture for each available page. For compound settings, changing one field preserves the rest, including unfamiliar parts of the value. | There is a layout · A full set of fields for RDS, Dial-in, COM+ tabs and options for component versions. |
| USR-09 | W | User | Delegated operator | Delegation of services | Delegation page for applicable service and computer users. Reproduce standard options, choice of services/SPN, visibility conditions and domain policy prohibitions. | The right to change the description does not give the ability to change the delegation. The correct list of services and the safety of extraneous parameters are checked. | 273/3745 | Check the status shown. Then the right to change the description does not give the ability to change the delegation. The correct list of services and the safety of extraneous parameters are checked. | There is a layout · Selecting specific SPNs and checking the availability of options on the standard. |

### Group

| ID | Profile | Class | Role and conditions | Home | Action | Expected result | FigCraft Page and ID | Test method | Status |
|---|---|---|---|---|---|---|---|---|---|
| GRP-01 | W | Group | Operator with the right to change composition | Group Properties | Creation and editing Security/Distribution, Domain Local/Global/Universal. Check allowed transformations and nesting restrictions by domain, membership, and scope. | Positive and negative examples for each type of transformation are checked against DC. | 273/2792 · 273/3355 · 273/5266 | Check the displayed condition. The positive and negative examples for each type of transformation are then checked against the DC. | There is a layout · All permitted and prohibited area transformations taking into account membership. |
| GRP-02 | W | Group | Operator with the right to change composition | Group members | General, Members, Member Of, Managed By, technical pages. Name, sAMAccountName, description, mail, notes, manager, manager's right to update membership checkbox. | Manager designation and membership write permission are checked separately on the attribute and DACL. | 273/585 · 273/2792 · 273/2838 · 273/2863 · 273/7106 | Check the status shown. Then the manager assignment and the membership write right are checked separately on the attribute and the DACL. | There is a layout |
| GRP-03 | W | Group | Operator with the right to change composition | Group members | Add/remove users, groups, computers and other allowed principals from cards and context menu. Change only selected direct membership relationships. | If added at the same time by another administrator, both independent records are saved. Repeated addition gives an unambiguous result. | 273/625 · 272/687 · 273/719 · 273/5643 · 273/7039 · 273/7062 | Check the status shown. Then, when added at the same time by another administrator, both independent entries are saved. Repeated addition gives an unambiguous result. | There is a layout |
| GRP-04 | W | Group | Operator with the right to change composition | Group memberships | Distinguish between direct membership, primary group and, if shown, nested membership. Handle loops, trusted domains, foreignSecurityPrincipal and unresolved SID. | The primary group is visible even if it is not in memberOf. Deleting a calculated relationship is not disguised as deleting a straight line. | 273/2741 · 273/2769 · 273/5266 · 273/7106 · 273/7133 | Check the status shown. The primary group is then visible even if it is not in memberOf. Deleting a calculated relationship is not disguised as deleting a straight line. | There is a layout |
| GRP-05 | W | Group | Operator with the right to change composition | Group members | For multi-thousand groups, support range reading of member up to the final range, regardless of the search page size. | In a group with 5,001 members, the first and last are available. Removing one leaves the rest and the parallel added participant. | 273/585 · 273/625 · 273/661 · 273/5643 | Check the status shown. Then in a group with 5,001 members, the first and last are available. Removing one leaves the rest and the parallel added participant. | There is a layout |
| GRP-06 | W | Group | Operator with the right to change composition | SAP Deployment Groups | Group inclusion of selected computers in a deployment group and exclusion of individual members. The UI shows the domain, group DN and the exact change of each member. | In the control OU, 50 test PCs have been added to the SAP target group. Repetition and partial refusal do not remove previous members. The result of acceptance is the state of the AD group. | 272/560 · 273/719 · 273/748 · 273/774 · 273/7039 | Check the status shown. The control OU then adds 50 test PCs to the SAP destination group. Repetition and partial refusal do not remove previous members. The result of acceptance is the state of the AD group. | There is a layout |

### Computer

| ID | Profile | Class | Role and conditions | Home | Action | Expected result | FigCraft Page and ID | Test method | Status |
|---|---|---|---|---|---|---|---|---|---|
| CMP-01 | W | Computer | Workstation operator | Creating a computer | Creation and preliminary preparation of a computer account, selection of an authorized user/attachment group, supported wizard parameters and creation location. | The specified statement performs a valid test join, subject to applicable account reuse restrictions. | 273/3332 · 273/7200 | Check the status shown. The specified operator then performs a valid test join, subject to the applicable account reuse restrictions. | There is a layout |
| CMP-02 | W | Computer | Workstation operator | Properties of WS-5103 | General, Operating System, Member Of, Location, Managed By, Object, Security, Attribute Editor and additional pages available. Display DNS name, type, description, OS/version, control owner and DC attributes. | Values ​​published by the machine itself are separated from editable fields. A disabled station is opened according to AD data. | 273/2883 · 273/2926 · 273/2947 · 273/3745 · 273/7133 | Check the status shown. The values ​​published by the machine itself are then separated from the editable fields. A disabled station is opened according to AD data. | There is a layout |
| CMP-03 | W | Computer | Workstation operator | Properties of WS-5103 | Rename an object, move, enable/disable, delete and Reset Account. For the reset command, explain the impact on the machine's trust channel, name the selected object. | Changing the object name and the name of the running OS is distinguishable. The reset requires separate confirmation; the result is verified at the test station. | 273/2883 · 273/2967 · 273/2987 · 273/5140 · 273/5160 · 273/5177 | Check the status shown. Then the change in the object name and the running OS name are distinguishable. The reset requires separate confirmation; the result is verified at the test station. | There is a layout |
| CMP-04 | W | Computer | Workstation operator | Computer management | The Manage command and installed tool commands open a specific machine in the appropriate system tool with a valid context. | A station with a different CN and DNS name was selected. The transition is addressed to the desired host. RPC/facility unavailability is explained separately from AD availability. | 273/3002 · 273/3025 | Check the status shown. Then a station with a different CN and DNS name is selected. The transition is addressed to the desired host. RPC/facility unavailability is explained separately from AD availability. | There is a layout |
| CMP-05 | W | Computer | Workstation operator | Branch controller | For DC objects, recognize special cards and actions. For workstations with LAPS or BitLocker, use EXT-03/04. | You cannot send a regular bulk delete or DC account reset via a route for a member computer. | 274/3956 · 274/4202 · 274/4264 | Check the status shown. Then you can't send a regular bulk delete or DC account reset to the regular computer route. | There is a layout |

### OU, container, contact or resource

| ID | Profile | Class | Role and conditions | Home | Action | Expected result | FigCraft Page and ID | Test method | Status |
|---|---|---|---|---|---|---|---|---|---|
| OTH-01 | W | OU, container, contact or resource | Operator according to rights | Division Properties | OU: creation, address and description, manager, deletion protection, subtree movement, delegation, applicable properties and child classes. Distinguish an OU from a regular container. | Nested OU moves with children. For a CN container, only operations permitted by the scheme, rights and the selected standard are available. | 273/3040 · 273/3381 · 273/4996 · 273/5016 · 271/7015 · 273/7154 · 273/7174 | Check the status shown. The nested OU is then moved with the children. For a CN container, only operations permitted by the scheme, rights and the selected standard are available. | There is a layout |
| OTH-02 | W | OU, container, contact or resource | Operator according to rights | Employee address | Contacts: create, name, address, phone numbers, organization, memberships, edit, move and delete. inetOrgPerson: master and pages of the actual established schema, including account operations, if applicable. | The contact does not receive the user's password dialog. The names of contact and user are consistently different in different OUs. | 273/2520 · 273/2552 · 273/3401 · 273/3427 · 273/5238 | Check the status shown. Then the contact does not receive the user's password dialog. The names of contact and user are consistently different in different OUs. | There is a layout |
| OTH-03 | W | OU, container, contact or resource | Operator according to rights | Publishing a resource | Published shared folders and printers: corresponding classes, master with UNC, placement, search by allowed fields, properties, keywords and resource commands by reference. | Publishing, searching and deleting a directory object are verified separately from the existence of a network resource. | 273/3448 · 273/3476 · 273/3497 · 273/3517 | Check the status shown. The publication, search, and deletion of the directory object are then verified separately from the existence of the network resource. | There is a layout |
| OTH-04 | W | OU, container, contact or resource | Operator according to rights | Object information | System and standard objects, including Builtin, domain groups, FSPs, service accounts, subclasses and extended schema objects: recognized class, rights, valid properties and operations. | For an unknown class there is a technical card and actions acceptable according to the standard. It is not considered a replacement for the required dedicated page. | 273/3080 | Check the status shown. Then for the unknown class there is a technical card and actions acceptable according to the standard. It is not considered a replacement for the required dedicated page. | There is a layout |
| OTH-05 | W | OU, container, contact or resource | Operator according to rights | Catalog diagram | The classes and child objects created by extensions, including resource and service objects, are determined by the schema and master inventory. Maintain required, optional, and master-specific fields. | For one custom class with a required attribute, an object is created and then opened by both consoles. | 275/1952 · 275/2072 · 273/5238 | Check the status shown. Then, for one custom class with a required attribute, an object is created and then opened by both consoles. | There is a layout |

### Object attribute

| ID | Profile | Class | Role and conditions | Home | Action | Expected result | FigCraft Page and ID | Test method | Status |
|---|---|---|---|---|---|---|---|---|---|
| ATT-01 | W / LDAP | Object attribute | Operator according to rights | Catalog diagram | Retrieve names, localized signatures, syntax, restrictions, unambiguity, applicability, and service attributes from a schema. For properties, distinguish between unset, unanswered, limited access, and not applicable as much as the server allows. | If the server does not allow you to distinguish the absence of a right from an empty field, an undefined status is shown. Blind value replacement is excluded. | 275/1952 · 275/2002 · 275/2026 · 273/3110 · 272/4420 · 273/5289 · 275/5706 | Check the status shown. Then, if the server does not allow you to distinguish between lack of permission and an empty field, an undefined status is shown. Blind value replacement is excluded. | There is a layout |
| ATT-02 | W / LDAP | Object attribute | Operator according to rights | LDAP entry card | Editors for strings, numbers and large integers, boolean, DN and links, UTC/Generalized Time and FILETIME, GUID/SID, bytes, enumerations and multi-valued fields. For binary formats, a representation with an explicit input format and length check. | Tested "never", zero, limit value, empty field, binary value and RU/EN time conversion. | 275/2026 · 275/2444 · 273/3110 · 273/3150 · 275/5548 · 275/5706 | Check the status shown. Then "never", zero, limit value, empty field, binary value and RU/EN time conversion are tested. | There is a layout |
| ATT-03 | W / LDAP | Object attribute | Operator according to rights | Description attribute values | Add, remove a single value, clear an entire attribute, apply or cancel. Process computed attributes, backlinks, system and sensitive values ​​according to AD and product policy. | An attempt to write directReports does not work like a regular write. Hidden passwords/keys are not uploaded through the universal editor. | 275/2124 · 275/2152 · 275/2175 · 275/2198 · 275/2219 · 275/2239 · 273/3150 · 275/7485 · 275/7513 · 275/7536 · 275/7559 · 275/7580 · 275/7600 | Check the status shown. Then the directReports write attempt fails like a normal write. Hidden passwords/keys are not uploaded through the universal editor. | There is a layout |
| ATT-04 | W / LDAP | Object attribute | Operator according to rights | Attribute Editor | Defined only, required/optional, read-only, system/calculated and other reference switches. The technical name is always searchable. | The set and value of the selected attribute are comparable to ADUC after the update. The schema extension is pulled up based on an explicit update. | 273/3110 | Check the status shown. The set and value of the selected attribute are then compared to the ADUC after the update. The schema extension is pulled up based on an explicit update. | There is a layout |
| ATT-05 | W / LDAP | Object attribute | Operator according to rights | Object information | Object: class, canonical name, creation/modification time, information and protection against accidental deletion. For a general technical card - DN, GUID and SID, if any. | When switching protection, extraneous ACEs are preserved and the necessary rights on the affected objects are respected. | 273/3080 · 273/7174 | Check the status shown. Then, when switching protection, the unrelated ACEs are preserved and the necessary rights on the affected objects are respected. | There is a layout |

### Object handle

| ID | Profile | Class | Role and conditions | Home | Action | Expected result | FigCraft Page and ID | Test method | Status |
|---|---|---|---|---|---|---|---|---|---|
| ACL-01 | W | Object handle | Administrator, auditor or delegate | Site security | Display owner, DACL, explicit and inheritable entries, subject and SID, enable/disable, scope, inheritance source, flags and class/property GUID. The found GUIDs are compared with the scheme and Extended Rights. | Unknown SID/GUID is displayed as ID. An unavailable SACL is not treated as empty. | 274/1672 · 274/1717 · 274/5671 | Check the status shown. The unknown SID/GUID is then displayed as an ID. An unavailable SACL is not treated as empty. | There is a layout |
| ACL-02 | W | Object handle | Administrator, auditor or delegate | Select delegation recipients | Editing owner and permissions, adding/removing ACEs, standard, extended, object- and attribute-specific rights, property sets, validated writes, control access rights. Request and record only the target part of the security descriptor. | After changing one right, the remaining parts of the descriptor, flags, and unknown ACEs are semantically preserved. A handle that is not write-safe is opened read-only with an explanation. | 274/1491 · 274/1672 · 274/1717 · 274/1818 · 274/5671 · 273/7220 | Check the status shown. Then, after changing one right, the remaining parts of the descriptor, flags, and unknown ACEs are semantically preserved. A handle that is not write-safe is opened read-only with an explanation. | There is a layout |
| ACL-03 | W | Object handle | Administrator, auditor or delegate | Disable inheritance? | Enable and disable inheritance, convert inherited permissions to explicit or delete by choice, propagate to descendants where the standard suggests it. | For the test OU, child user and child OU, the source, flags and resulting action are reconciled. Protected objects are not accepted as ordinary heirs. | 274/1748 · 274/1767 · 274/1793 | Check the status shown. Then the source, flags, and resulting action are reconciled for the test OU, child user, and child OU. Protected objects are not accepted as ordinary heirs. | There is a layout |
| ACL-04 | W | Object handle | Administrator, auditor or delegate | Site audit | Audit (SACL), success/failure, subject, operations and scope. Treat read and write audit privileges separately from read and change DACLs. | The operator can change the allowed DACL if the SACL is inaccessible, which remains the same after the operation. | 274/1838 · 274/1857 | Check the status shown. The operator can then change the allowed DACL if the SACL is not available, which remains the same after the operation. | There is a layout |
| ACL-05 | W | Object handle | Administrator, auditor or delegate | Efficient access | Effective Access: account selection, calculation with standard-equivalent semantics, nested groups and object rights; display calculation restrictions if the context is incomplete. | Compare with Windows for Owner, Nested Group, Explicit Deny, and Delegated Rights. An unverified calculation will not be issued for permission granted. | 274/1886 | Check the status shown. Then compare with Windows for Owner, Nested Group, Explicit Deny, and Delegated Rights. An unverified calculation will not be issued for permission granted. | There is a layout · Reconciliation of calculated access on a reference token. |
| ACL-06 | W | Object handle | Administrator, auditor or delegate | Delegation of control | Delegation wizard for a domain/OU: multiple recipients, standard templates for managing users, resetting passwords, reading information, changing group composition, joining computers, managing GPO links, RSoP and inetOrgPerson according to the standard. | Help desk performs the selected operation on the child of its OU. Failure outside OU confirmed. | 274/1471 · 274/1516 · 274/1537 · 274/1567 · 274/1593 · 274/1612 · 274/1637 · 274/1654 | Check the status shown. The help desk then performs the selected operation on the child of its OU. Failure outside OU confirmed. | There is a layout |
| ACL-07 | W | Object handle | Administrator, auditor or delegate | Selecting delegated tasks | Custom Wizard Task: Scope, Object Types, Create/Delete, General Rights, Property Rights, and Extended Rights. Show recipients, scope, and ACL changes before applying. | After the master, specific ACEs on the parent and effective action on the child are checked. Rerunning does not propagate equivalent entries. | 274/1516 · 274/1537 · 274/1567 | Check the status shown. Then, after the master, the specific ACEs on the parent and the effective action on the child are checked. Rerunning does not propagate equivalent entries. | There is a layout |
| ACL-08 | W | Object handle | Administrator, auditor or delegate | Efficient access | Take into account protected principals, built-in group restrictions, AdminSDHolder/SDProp and unavailability of some data. The final decision on recording always rests with the DC. | UI reports failure or actual protection status. Does not silently modify AdminSDHolder or bypass restrictions. | 274/1886 · 274/7341 | Check the status shown. The UI then reports the failure or actual protection status. Does not silently modify AdminSDHolder or bypass restrictions. | There is a layout |

### Domain/DC

| ID | Profile | Class | Role and conditions | Home | Action | Expected result | FigCraft Page and ID | Test method | Status |
|---|---|---|---|---|---|---|---|---|---|
| DOM-01 | W | Domain/DC | Domain Administrator | Domain Properties | Domain properties, DNS/NetBIOS identification, DFL/FFL and properties, pages, wizards and root extensions by reference. Changing the domain and controller is possible before performing the operation. | When you open a child domain, its parameters and current DC are shown. | 274/3771 · 274/3803 | Check the status shown. Then, when you open a child domain, its settings and current DC are shown. | There is a layout |
| DOM-02 | W | Domain/DC | Domain Administrator | Domain Properties | View the owners of three domain FSMOs and routine transfer of RID Master, PDC Emulator and Infrastructure Master. Check current owner, target writable DC domain and confirmation. | On a disposable stand, the transmission of each role is verified with an independent tool. The owner's unavailability does not switch the operation to a forced takeover. | 274/3771 · 274/3827 · 274/4544 · 274/4567 · 274/4585 · 274/4608 · 274/4626 · 274/4649 · 274/7240 | Check the status shown. Then, on a disposable stand, the transmission of each role is verified with an independent tool. The owner's unavailability does not switch the operation to a forced takeover. | There is a layout |
| DOM-03 | W | Domain/DC | Domain Administrator | Promote domain level | Increase the domain functional level when the command is present in the profile. Show the current and acceptable level, verifiable prerequisites, scope and return restrictions. | A compatible stand allows modification, an incompatible one rejects it. Promoting forest levels and changing forest roles are not included in this command. | 274/3851 · 274/3874 · 274/3897 · 274/7263 | Check the status shown. Then the compatible stand allows the change, the incompatible one rejects it. Promoting forest levels and changing forest roles are not included in this command. | There is a layout |
| DOM-04 | W | Domain/DC | Domain Administrator | Resulting policy | Policy/RSoP Transitions: Planning/Logging actions and available GPO link tabs or commands are rendered in the context where the reference and installed components provide them. | The tool gets a specific object and mode. The missing component is diagnosed. The GPO's own editor is not included in the scope of these actions. | 274/3912 · 274/3938 | Check the status shown. The tool then obtains the specific object and mode. The missing component is diagnosed. The GPO's own editor is not included in the scope of these actions. | There is a layout |
| DOM-05 | W | Domain/DC | Domain Administrator | Decommissioning the controller | Removing a permanently retired DC is a separate metadata cleanup script with a platform-prescribed mechanism, partner selection, GC/role checking, and precise confirmation. | In an isolated forest, account and controller metadata are mapped. Normal deletion of an LDAP object does not count. | 274/4134 · 274/4159 · 274/4184 | Check the status shown. The isolated forest then maps the account and controller metadata. Normal deletion of an LDAP object does not count. | There is a layout · A separate branch for cleaning the metadata of the DC being written. |

### RODC

| ID | Profile | Class | Role and conditions | Home | Action | Expected result | FigCraft Page and ID | Test method | Status |
|---|---|---|---|---|---|---|---|---|---|
| ROD-01 | W | RODC | Domain Administrator or RODC Delegate | Branch controller | Preliminary creation of an RODC account in Domain Controllers, selection of site, options and delegated administrator within the regular master. | The pre-created account was recognized by the standard RODC installation wizard. Installing the server role remains an external operation. | 274/3956 · 274/3980 · 274/4009 | Check the status shown. The pre-created account is then recognized by the standard RODC installation wizard. Installing the server role remains an external operation. | There is a layout |
| ROD-02 | W | RODC | Domain Administrator or RODC Delegate | Branch controller | Password Replication Policy (PRP): Caching enable/disable, available subjects, cached and authenticated accounts, resulting policy. | The result and reason are reproduced for the allowed and prohibited user. The listing contains identifiers, not secrets. | 274/3956 · 274/4027 · 274/4054 · 274/4072 | Check the status shown. Then the result and reason are reproduced for the allowed and prohibited user. The listing contains identifiers, not secrets. | There is a layout |
| ROD-03 | W | RODC | Domain Administrator or RODC Delegate | Password Replication Policy | Pre-population of the cache using the standard mechanism, viewing applicable Password Replication information from the account side and delegated administration of a specific RODC. | The requested action takes place only for a valid subject. Errors in rights, policy and communication with writable DC are distinguishable. | 274/4027 · 274/4072 · 274/4093 · 274/4116 | Check the status shown. The requested action then occurs only for the valid subject. Errors in rights, policy and communication with writable DC are distinguishable. | There is a layout |
| ROD-04 | W | RODC | Domain Administrator or RODC Delegate | Decommissioning the controller | When decommissioning RODCs, support branches of the reference master, including a list of affected accounts, exports, and explicitly selected actions for them when the master prompts it. | Check on a consumable stand with synthetic subjects. The results for the RODC object and the affected accounts are separate. | 274/4134 · 274/4159 · 274/4184 | Check the status shown. Then test on a consumable stand with synthetic subjects. The results for the RODC object and the affected accounts are separate. | There is a layout |

### Expansion

| ID | Profile | Class | Role and conditions | Home | Action | Expected result | FigCraft Page and ID | Test method | Status |
|---|---|---|---|---|---|---|---|---|---|
| EXT-01 | E | Expansion | Operator with extension rights | Extension compatibility | Inventory displaySpecifiers, locale, registration and version of required snap-ins/COM components on Windows, context menus, wizards, tabs, icons and object names. | Two machines with the same domain and a different set of extensions give an understandable difference in statements. | 274/4331 | Check the displayed condition. Then two machines with the same domain and a different set of extensions give an explainable difference in statements. | There is a layout · check installed versions |
| EXT-02 | E | Expansion | Operator with extension rights | Computer management | For each required extension, select an implementation: your own equivalent function or a proven system adapter. The Windows option isolates external component failures. An untrusted component is not automatically launched based on directory metadata. | An unknown or crashed extension does not break the window and basic operations. Publisher, version, platforms and status are indicated. | 273/3002 · 273/3025 · 274/4331 | Check the status shown. Then an unknown or crashed extension does not break the window and basic operations. Publisher, version, platforms and status are indicated. | There is a layout · check installed versions |
| EXT-03 | E | Expansion | Operator with extension rights | Windows LAPS | Windows LAPS: computer tab for allowed operators, current admin account, view/copy password by explicit action, expiration time, set time or immediate expiration. Take into account the encrypted version and decryption rights. Legacy LAPS is inventoried separately. | Compare read, fail and change deadline with Windows LAPS UI. The term change is separated from the actual rotation by the client. The secret is not included in logs, exports, or the general search card. | 274/4202 · 274/4227 · 274/4242 · 274/7281 · 274/7306 | Check the status shown. Then compare read, fail and change deadlines with Windows LAPS UI. The term change is separated from the actual rotation by the client. The secret is not included in logs, exports, or the general search card. | There is a layout · check installed versions |
| EXT-04 | E | Expansion | Operator with extension rights | BitLocker Recovery | BitLocker Recovery Password Viewer: select a computer, its recovery records with identifiers, search by the first eight characters of the Password ID in the available forest and show the allowed record. | Multiple entries for machine, ambiguous match, different domain, and delegated operator failure verified. The key is revealed only by explicit action. | 274/4264 · 274/4284 · 274/4310 · 274/7321 | Check the status shown. Then multiple entries for machine, ambiguous match, different domain, and delegated operator failure are checked. The key is revealed only by explicit action. | There is a layout · check installed versions |
| EXT-05 | E | Expansion | Operator with extension rights | Extension compatibility | Inventory user taskpads, additional node/namespace/toolbar, corporate commands, Exchange pages and other installed extensions. For each, assign the equivalent of a working script, including arguments, selection context, and privileges. | The customer's working set has been completely completed. The very fact of detecting a DLL, displaying raw attributes, or a shortcut to dsa.msc does not close the line. | 274/4331 | Check the status shown. The customer's working set is then fully completed. The very fact of detecting a DLL, displaying raw attributes, or a shortcut to dsa.msc does not close the line. | There is a layout · Corporate taskpads, commands and tabs on the actual inventory. · check installed versions |
| EXT-06 | E | Expansion | Operator with extension rights | Extension compatibility | For Fedora, set the status of each extension script. An equivalent native interface is possible. An external service/Windows host is only allowed as a consistent profile option describing dependency, trust, and denial. | If there is no dependency, the exact cause is shown. The Windows result is never automatically transferred to the Linux output. | 274/4331 | Check the status shown. Then, if there is no dependency, the exact cause is shown. The Windows result is never automatically transferred to the Linux output. | There is a layout · Functional equivalents of extensions for each target platform. · check installed versions |

### Operation

| ID | Profile | Class | Role and conditions | Home | Action | Expected result | FigCraft Page and ID | Test method | Status |
|---|---|---|---|---|---|---|---|---|---|
| OPS-01 | W / LDAP | Operation | Operator according to rights | Changing group composition | Show active identity and purpose before recording. For deletion, computer reset, bulk edit, ACL, roles and DFL show consequences and confirmation. Minor edits are saved using Apply/OK with errors shown at the field level. | Confirmation is linked to the generated transaction. Changing the allocation, domain, or session invalidates the old intent. | 273/719 · 273/1039 · 271/1185 · 271/1235 · 273/2967 · 273/5039 | Check the displayed condition. The confirmation is then linked to the generated transaction. Changing the allocation, domain, or session will invalidate the old intent. | There is a layout |
| OPS-02 | W / LDAP | Operation | Operator according to rights | Group composition updated | After recording, check the result on the same DC when the state is readable. Distinguish between server accepted, read accepted, rejected, partially completed, and unknown. Consider replication latency. | Loss of an answer and conflict are resolved by rereading; For a password, the fact of acceptance is not replaced by reading the password or a test login. | 273/748 · 273/774 · 273/993 · 273/1062 · 271/1211 · 271/1260 · 271/1289 · 271/1426 · 273/2987 · 273/5059 · 273/7062 | Check the status shown. The loss of the answer and the conflict are then resolved by rereading; For a password, the fact of acceptance is not replaced by reading the password or a test login. | There is a layout |
| OPS-03 | W / LDAP | Operation | Operator according to rights | Object modified by another operator | Use server-supported prerequisites, atomic add/remove, or equivalent checks before conflicting entries. USN can only be compared in the context of one DC. In the absence of an atomic mechanism, document the race window and block unsafe replacement of an entire set. | Two administrators change the same and different attributes, member list and DACL. The remaining constraints are reproducible. | 273/3623 | Check the status shown. The two administrators then change one and different attributes, the member list, and the DACL. The remaining constraints are reproducible. | There is a layout |
| OPS-04 | W / LDAP | Operation | Operator according to rights | Action Log | Maintain local activity log: UTC time, operator, target DC, object GUID, activity type, activity ID, status and safe error code. Access, retention, and export are determined by organizational policy. | The local operation is matched with events on the DC by time, DC, subject and object when domain auditing is enabled. DC events are not expected to have the same correlation ID. | 272/4437 · 272/4465 · 272/4494 | Check the status shown. The local operation is then matched with events on the DC by time, DC, subject and object with domain auditing enabled. DC events are not expected to have the same correlation ID. | There is a layout |
| OPS-05 | W / LDAP | Operation | Operator according to rights | Windows LAPS | Hide user passwords, LAPS, BitLocker, tokens and sensitive attributes in logs, telemetry, diagnostics, export and cache. Copying the secret is configured by policy, clearing the buffer's own value is set by a timeout, if it is still there. | Test secret tokens are missing from all standard output files. The UI warns if an external buffer manager may save a copy. | 274/4202 · 274/4227 · 274/4264 · 274/4284 · 274/4310 · 272/4437 · 272/4494 · 274/7281 · 274/7306 · 274/7321 | Check the status shown. Then the test secret tokens are missing from all regular output files. The UI warns if an external buffer manager may save a copy. | There is a layout |
| OPS-06 | W / LDAP | Operation | Operator according to rights | Insufficient read permissions | Diagnostics of DNS/KDC/TLS, signing/CBT, connection to DC/GC, LDAP errors, size restrictions, ACL failure, password policy, network disconnection. Display a clear Russian message, machine code and a specific elimination step. | You can distinguish between invalid base, missing object, access denied, missing component, and incomplete read. Details are suitable for Service Desk. | 272/4420 · 272/4465 · 273/4935 · 273/5289 | Check the status shown. You can then differentiate between invalid base, missing object, access denied, missing component, and incomplete read. Details are suitable for Service Desk. | There is a layout |
| OPS-07 | W / LDAP | Operation | Operator according to rights | Profile acceptance | Delivery for Windows - signed package with silent installation/update/removal, support for deployment via MECM and version detection. For Fedora, a signed RPM, a list of dependencies, and a standalone closed-loop kit. No external telemetry by default. | Clean stations perform installation, upgrading from a previous version, downgrading to a compatible version, and uninstalling. Profiles are saved according to a documented policy; AD objects are not modified by the installer. | — | Clean stations perform installation, upgrading from a previous version, downgrading to a compatible version, and uninstalling. Profiles are saved according to a documented policy; AD objects are not modified by the installer. | Verification beyond prototype |

### Application

| ID | Profile | Class | Role and conditions | Home | Action | Expected result | FigCraft Page and ID | Test method | Status |
|---|---|---|---|---|---|---|---|---|---|
| QLT-01 | W / LDAP | Application | QA / support | Searching in progress | Slint responsiveness and cancellation of long reads. The proposed stand is 4 vCPUs, 8 GB RAM, SSD, RTT to DC ≤20 ms, warmed up DNS/ticket, 100 thousand objects. The results of a cold start should be measured separately. | p95 to first directory screen ≤3 s after session establishment; first page of OU/indexed query ≤2 s; UI response to cancellation ≤250 ms. Measured for 30 runs of each scenario and OS, with page size published. | 272/4362 · 272/4380 | Check the status shown. Then p95 to the first directory screen ≤3 s after session establishment; first page of OU/indexed query ≤2 s; UI response to cancellation ≤250 ms. Measured for 30 runs of each scenario and OS, with page size published. | There is a layout |
| QLT-02 | W / LDAP | Application | QA / support | Group members | With 10 thousand objects in the OU, 5,001 group members, tree depth of 20 and 100 thousand search results, use lazy loading and limited parallelism. At RTT 150ms, show progress and allow cancellation. | No silent truncation and UI freezing. With 10 repeated open/close cycles, the growth of a stable working set after warming up is ≤15%. | 273/661 · 275/2286 · 275/2312 · 272/4362 · 272/4380 | Check the status shown. Then there is no silent truncation and freezing of the UI. With 10 repeated open/close cycles, the growth of a stable working set after warming up is ≤15%. | There is a layout |
| QLT-03 | W / LDAP | Application | QA / support | Computers | Russian interface is required, English is the second reference language. Localize errors, forms and units, preserve technical attribute names. Support HiDPI, light/dark theme and high contrast. | At scales of 100, 150 and 200%, key shapes are available at 1366x768 with scrolling. Long DN and Cyrillic alphabet are copied completely. | 271/6865 · 271/6893 | Check the status shown. Then at 100, 150 and 200% scale the key shapes are available at 1366x768 with scrolling. Long DN and Cyrillic alphabet are copied completely. | There is a layout · English locale, dark and high-contrast themes, HiDPI. |
| QLT-04 | W / LDAP | Application | QA / support | Two computers selected | Keyboard navigation, visible focus, element labels, reading selection status, errors and confirmations by OS accessibility tools. | On Windows with Narrator and on Fedora with Orca, you can connect, search, open a card, and change a group without a mouse. | 271/1129 · 271/1185 · 272/5581 · 273/5612 | Check the status shown. Then on Windows with Narrator and on Fedora with Orca without a mouse, connect, search, open a card and change the group. | There is a layout · Full Tab bypass and Narrator check. |
| QLT-05 | W / LDAP | Application | QA / support | Sharing saved queries | Escape user entries separately for LDAP filter and DN. Validate imported XML, old profiles, and extension entries with a size limit. Prevent external XML entities and request content execution. | Checked special characters, large and damaged document. Opening a request does not initiate extraneous network access. | 272/497 · 271/6934 | Check the status shown. Then special characters, large and damaged documents were checked. Opening a request does not initiate extraneous network access. | There is a layout |
| QLT-06 | W / LDAP | Application | QA / support | Profile acceptance | Available dependencies, licenses, package contents (SBOM), signed release origin, reproducible build instructions. Signing keys are separate from the normal build. | Exploitation accepts offline packet, checksums, signature verification, network dependency list and update instruction. | — | Exploitation accepts offline packet, checksums, signature verification, network dependency list and update instruction. | Verification beyond prototype |
| QLT-07 | W / LDAP | Application | QA / support | Administrator Help | Help in Russian: connection, work actions, rights, group changes, status values, diagnostic messages, replication features, matrix of versions and extensions. | The operator performs standard tasks according to user help; the engineer reproduces the failure according to the maintenance instructions. | 272/4517 | Check the status shown. The operator then performs reference tasks using the user help; the engineer reproduces the failure according to the maintenance instructions. | There is a layout |
| QLT-08 | W / LDAP | Application | QA / support | Profile acceptance | Testability: comparison of diffs of attributes, memberships, rights and side effects, independent observer and binding of the result to the Vetka version and stand. | The release includes protocols for functional, negative, load, platform and installation acceptance. | — | The release includes protocols for functional, negative, load, platform and installation acceptance. | Verification beyond prototype |

### Record or diagram

| ID | Profile | Class | Role and conditions | Home | Action | Expected result | FigCraft Page and ID | Test method | Status |
|---|---|---|---|---|---|---|---|---|---|
| LDAP-01 | LDAP | Record or diagram | Permissions of active bind | LDAP Browser | Check server capabilities and RootDSE. | Read naming contexts, OID controls and extensions. | 275/1913 · 275/5521 | Check the status shown. Then read naming contexts, OID controls and extensions. | There is a layout |
| LDAP-02 | LDAP | Record or diagram | Permissions of active bind | Matching rules | Open schema of unknown class. | Check inheritance, syntax and rules. | 275/2002 · 275/5548 | Check the status shown. Then check the inheritance, syntax and rules. | There is a layout |
| LDAP-03 | LDAP | Record or diagram | Permissions of active bind | Profile acceptance | Open a record according to the scheme. | Distinguish between references, bytes, list and calculated field. | — | Distinguish between references, bytes, list and calculated field. | Requires detail |
| LDAP-04 | LDAP | Record or diagram | Permissions of active bind | Record created | Create entry. | Check mandatory cn and server confirmation. | 275/2098 | Check the status shown. Then check the required cn and server confirmation. | There is a layout |
| LDAP-05 | LDAP | Record or diagram | Permissions of active bind | Description attribute values | Change a multi-valued field. | Compare value removal and clearing, fix constraintViolation. | 275/2124 · 275/2152 · 275/2175 · 275/2198 · 275/2219 · 275/2239 · 275/7485 · 275/7513 · 275/7536 · 275/7559 · 275/7580 · 275/7600 | Check the displayed condition. Then compare value removal and clearing, fix constraintViolation. | There is a layout |
| LDAP-06 | LDAP | Record or diagram | Permissions of active bind | LDAP Search Results | Perform Search and get the next page. | Check base, one, sub, filter and attributes. | 275/2286 · 275/2312 | Check the status shown. Then check base, one, sub, filter and attributes. | There is a layout |
| LDAP-07 | LDAP | Record or diagram | Permissions of active bind | Attribute comparison | Compare value. | Read LDAP Compare response. | 275/2330 · 275/2350 | Check the status shown. Then read the LDAP Compare response. | There is a layout |
| LDAP-08 | LDAP | Record or diagram | Permissions of active bind | Rename or move an entry | Change RDN or parent. | Check new DN after ModifyDN. | 275/2368 · 275/2391 | Check the status shown. Then check the new DN after ModifyDN. | There is a layout |
| LDAP-09 | LDAP | Record or diagram | Permissions of active bind | Delete LDAP entry? | Delete entry. | Check target DN and server confirmation. | 275/2409 · 275/2429 | Check the status shown. Then check the target DN and server confirmation. | There is a layout |

## Screens and Actions Reference

The first number is the page ID, the second is the frame ID. To search the layer tree, use the persistent name from the “Frame” column. The Transitions column contains the actual target IDs.


### Session and catalog

| Page/ID | Frame | Requirements | Transitions |
|---|---|---|---|
| 271 / 297 | profiles · Connection to the directory | NAV-06, SES-01, SES-03, SES-07 | 318, 1913 |
| 271 / 318 | signin · Connection parameters | SES-01, SES-03 | 297, 352, 4667, 6934 |
| 271 / 352 | alternate · Another account | SES-03 | 318, 4667 |
| 271 / 375 | sessionerr · Connection interrupted | SES-03, SES-04 | 297, 318, 400 |
| 271 / 400 | dc · Change controller | SES-01, SES-02 | 4667 |
| 271 / 1080 | workspace · Computers | NAV-01, NAV-04 | 435, 525, 1307, 2466, 2792, 2883, 3771, 4667, 6808, 6964 |
| 271 / 1129 | selected · Two computers selected | NAV-04, OBJ-03, QLT-04 | 1080, 1161, 1185, 1235 |
| 271 / 1161 | actions · Actions with selected objects | NAV-04, OBJ-03 | 1129, 1185, 1235, 2792, 3535 |
| 271 / 1185 | del · Delete two computers? | NAV-04, OBJ-03, OPS-01, QLT-04 | 1129, 1211 |
| 271 / 1211 | deldone Result of removal | OBJ-03, OPS-02 | 6838 |
| 271 / 1235 | multi · Properties of multiple objects | OBJ-05, OPS-01 | 1129, 1260 |
| 271 / 1260 | multidiff · Apply new description? | OBJ-05, OPS-02 | 1235, 1289 |
| 271 / 1289 | multidone · Result of mass editing | OBJ-05, OPS-02 | 1129 |
| 271 / 1307 | view · Catalog view | NAV-02, NAV-03, NAV-06 | 1080, 1345, 1377 |
| 271 / 1345 | advanced · Advanced catalog view | NAV-01, NAV-02 | 3080, 4667 |
| 271 / 1377 | export List export | NAV-05 | 1080, 1307 |
| 271 / 1403 | rodcwrite · Selecting a controller for recording | SES-02, SES-06 | 2466, 4667 |
| 271 / 1426 | timeout · Recording outcome unknown | OPS-02, SES-06 | 560, 774 |
| 271 / 1449 | ticket · Kerberos ticket has expired | SES-03, SES-06 | 297, 318, 352 |
| 271 / 4667 | Vetka · Domain directory | NAV-01, NAV-04 | 297, 435, 525, 1080, 1307, 1345, 2466, 2792, 3080, 3172, 3771, 3803, 3956 |
| 271 / 5463 | failedconn · Controller unavailable | SES-01, SES-03 | 297, 400 |
| 271 / 5480 | domainaccess · Login rejected | SES-03, SES-04 | 297, 352 |
| 271 / 5497 | newstart · Connection to the catalog | SES-01, SES-07 | 318, 352 |
| 271 / 5740 | signinSmall · Connection parameters | SES-01, SES-03 | 297, 352, 4667 |
| 271 / 6808 | onepc · One computer selected | NAV-04, OBJ-03 | 1080, 1129, 2883 |
| 271 / 6838 | afterdel · Computers | NAV-04, OBJ-03 | 4667 |
| 271 / 6865 | compact Computers | NAV-01, NAV-03, QLT-03 | 1161, 4667, 6808, 6893 |
| 271 / 6893 | narrowtree · Catalog tree | NAV-01, QLT-03 | 435, 2792, 3803, 6865 |
| 271 / 6917 | nopc · Empty department | FND-01, NAV-03 | 1080, 3172 |
| 271 / 6934 | authfaults Connection diagnostics | QLT-05, SES-03, SES-04 | 318, 375, 1449 |
| 271 / 6964 | rightblank · Actions of the current folder | NAV-04, OBJ-01 | 1080, 1307, 3172, 4667 |
| 271 / 6985 | rightuser · User actions | NAV-04, USR-01 | 1612, 2466, 3306, 4952, 5140, 5307 |
| 271 / 7015 | rightou · Unit actions | NAV-04, OTH-01 | 1471, 3040, 3172, 4996 |

### Search and selection

| Page/ID | Frame | Requirements | Transitions |
|---|---|---|---|
| 272 / 435 | saved · Saved queries | FND-04 | 466, 497, 560, 5342 |
| 272 / 466 | query · Edit query | FND-01, FND-02 | 435, 525 |
| 272 / 497 | xml · Exchange of saved queries | FND-04, QLT-05 | 435 |
| 272 / 525 | criteria · Search by criteria | FND-01, FND-02 | 466, 1011, 4667, 8100 |
| 272 / 560 | sapfound · SAP Deployment Groups | FND-04, GRP-06 | 435, 585, 1080 |
| 272 / 687 | pickpc · Selecting computers | FND-05, GRP-03 | 625, 719, 7080 |
| 272 / 842 | pickname · Leader selection | FND-05 | 798, 868 |
| 272 / 868 | names · Two matches found | FND-05 | 798, 842, 899, 946 |
| 272 / 1011 | gc · Search by forest | FND-01, SES-05 | 1039, 1080 |
| 272 / 4362 | loading · Searching | QLT-01, QLT-02 | 4380 |
| 272 / 4380 | partial · Search stopped | FND-06, QLT-01, QLT-02 | 525, 2466 |
| 272 / 4400 | empty · No matches | FND-01, NAV-03 | 1080 |
| 272 / 4420 | deniedread · Insufficient read permissions | ATT-01, OPS-06 | 352, 4667 |
| 272 / 4437 | journal · Action log | OPS-04, OPS-05 | 4465, 4494, 4667 |
| 272 / 4465 | jdetail Operation Details V-1842 | OPS-04, OPS-06, V-1842 | 774, 4437 |
| 272 / 4494 | jexport Log export | OPS-04, OPS-05 | 4437 |
| 272 / 4517 | help · Administrator help | QLT-07 | 318, 585, 1426, 1471, 4331, 4667 |
| 272 / 5342 | queryops · Request actions | FND-04 | 435, 466, 497, 5369, 5389, 5406 |
| 272 / 5369 | querymove · Change query location | FND-04 | 435 |
| 272 / 5389 | queryfolder New query folder | FND-04 | 435 |
| 272 / 5406 | querydel · Delete a saved query? | FND-04 | 435, 5426 |
| 272 / 5426 | qdeleted · Requests folder is empty | FND-04 | 466, 4667 |
| 272 / 5443 | limit Search limit reached | FND-06 | 525, 4667 |
| 272 / 5581 | namesSmall · Two matches found | FND-05, QLT-04 | 798, 842, 899, 946 |
| 272 / 8100 | typical · Typical queries | FND-03 | 435, 8113, 8124, 8135 |
| 272 / 8113 | offusers · Disabled users | FND-03 | 8100 |
| 272 / 8124 | lockedusers · Blocked users | FND-03 | 8100 |
| 272 / 8135 | inactiveusers · Inactive for 90 days | FND-03 | 8100 |

### Object properties

| Page/ID | Frame | Requirements | Transitions |
|---|---|---|---|
| 273 / 585 | group · Group members | GRP-02, GRP-05 | 560, 625, 687, 1672, 2792, 2838, 7039, 7106 |
| 273 / 625 | groupmore · Group members | GRP-03, GRP-05 | 560, 661, 687, 2792, 2838 |
| 273 / 661 | groupend · Group members | GRP-05, QLT-02 | 560, 687 |
| 273 / 719 | groupdraft · Change of group composition | GRP-03, GRP-06, OPS-01 | 625, 748 |
| 273 / 748 | groupack · Group composition updated | GRP-06, OPS-02 | 560, 774 |
| 273 / 774 | groupverified · Membership verified | GRP-06, OPS-02 | 560 |
| 273 / 798 | org · Properties of Anna Belyaeva | FND-05, USR-02 | 842, 1672, 2466, 2590, 2712, 2741, 3110, 5077, 5095 |
| 273 / 899 | orgdone · Properties of Anna Belyaeva | FND-05, USR-02 | 842, 993, 1080, 1672, 2466, 2590, 2712, 2741, 3110 |
| 273 / 946 | orgmain · Properties of Anna Belyaeva | FND-05, USR-02 | 842, 993, 1080, 1672, 2466, 2590, 2712, 2741, 3110 |
| 273 / 993 | usersaved · Properties of Anna Belyaeva | OBJ-02, OPS-02 | 1080 |
| 273 / 1039 | gcuser · Properties of Peter Sokolov | OPS-01, SES-05 | 1011, 1062 |
| 273 / 1062 | gcdone Description saved | OPS-02, SES-05 | 1011 |
| 273 / 2466 | user · Properties of Anna Belyaeva | USR-01, USR-02 | 798, 1080, 1672, 2520, 2552, 2590, 2712, 2741, 3110, 3652, 6985 |
| 273 / 2520 | address · Employee address | OTH-02, USR-02 | 2466 |
| 273 / 2552 | phones · Phones and notes | OTH-02, USR-02 | 2466 |
| 273 / 2590 | account · Account | USR-03, USR-04 | 1612, 2466, 2624, 2659, 2684 |
| 273 / 2624 | hours · Allowed entry hours | USR-03 | 2590 |
| 273 / 2659 | stations · Login to workstations | USR-03 | 2590 |
| 273 / 2684 | flags · Account settings | USR-04 | 2590 |
| 273 / 2712 | profile · User profile | USR-06 | 2466 |
| 273 / 2741 | memberOf · Group memberships | GRP-04, USR-07 | 2466, 2769 |
| 273 / 2769 | primary · Assign primary group? | GRP-04, USR-07 | 2741 |
| 273 / 2792 | gengroup · Group properties | GRP-01, GRP-02 | 560, 585, 1672, 2838, 3110, 5266, 7106 |
| 273 / 2838 | managed Group management | GRP-02 | 2792, 2863 |
| 273 / 2863 | managerpick Manager selection | FND-05, GRP-02 | 2838 |
| 273 / 2883 | pc Properties of WS-5103 | CMP-02, CMP-03, WS-5103 | 1080, 2926, 2947, 2967, 3002, 3745, 4202, 4264, 7133 |
| 273 / 2926 | os · Operating system | CMP-02 | 2883 |
| 273 / 2947 | pcloc · Computer location | CMP-02 | 2883 |
| 273 / 2967 | pcreset · Reset WS-5103 account? | CMP-03, OPS-01, WS-5103 | 2883, 2987 |
| 273 / 2987 | pcresetdone · Account reset | CMP-03, OPS-02 | 2883 |
| 273 / 3002 | managepc · Computer management | CMP-04, EXT-02 | 2883, 3025 |
| 273 / 3025 | manageout · Tool open | CMP-04, EXT-02 | 2883 |
| 273 / 3040 | ou · Subdivision properties | OBJ-03, OTH-01 | 1471, 1672, 3110, 4667, 7015, 7154, 7174 |
| 273 / 3080 | objects · Object details | ATT-05, OTH-04 | 1345 |
| 273 / 3110 | attr · Attribute editor | ATT-01, ATT-02, ATT-04 | 2466, 3150, 5548 |
| 273 / 3150 | attedit Editing an attribute | ATT-02, ATT-03 | 3110 |
| 273 / 3172 | new · Create object | OBJ-01, USR-01 | 2072, 3205, 3332, 3355, 3381, 3401, 3448, 4667 |
| 273 / 3205 | newuser · New user | OBJ-01, USR-01 | 3172, 3240 |
| 273 / 3240 | newpass · Password and parameters | USR-01 | 3205, 3265 |
| 273 / 3265 | newreview · New user verification | OBJ-01, USR-01 | 3240, 3291 |
| 273 / 3291 | newdone · User created | OBJ-01, USR-01 | 4667 |
| 273 / 3306 | copy Copy user | OBJ-04, USR-01 | 2466, 3205 |
| 273 / 3332 | newpc · Building a computer | CMP-01, OBJ-01 | 2883, 3172, 7200 |
| 273 / 3355 | newgroup · Create a group | GRP-01, OBJ-01 | 2792, 3172 |
| 273 / 3381 | newou · Creation of a subdivision | OBJ-01, OTH-01 | 3040, 3172 |
| 273 / 3401 | contact · Create a contact | OTH-02 | 3172, 3427 |
| 273 / 3427 | contactcard · Contact properties | OTH-02 | 4667 |
| 273 / 3448 | resource · Publishing a resource | OTH-03 | 3172, 3476, 3497 |
| 273 / 3476 | resourcecard · Shared folder properties | OTH-03 | 4667 |
| 273 / 3497 | printer · Publish printer | OTH-03 | 3172, 3517 |
| 273 / 3517 | printdone Printer published | OTH-03 | 4667 |
| 273 / 3535 | move · Moving objects | OBJ-02, OBJ-06 | 1129, 3561, 3602 |
| 273 / 3561 | movereview · Confirm move | OBJ-02, OBJ-06 | 3535, 3584 |
| 273 / 3584 | moved · Objects moved | OBJ-02 | 1080 |
| 273 / 3602 | crossmove Cross-domain transfer | OBJ-06 | 3535 |
| 273 / 3623 | conflict · Object modified by another operator | OBJ-07, OPS-03 | 2883 |
| 273 / 3652 | special · Additional user pages | USR-07, USR-08 | 2466, 3676, 3698, 3720, 3745 |
| 273 / 3676 | certs Published certificates | USR-07 | 2466 |
| 273 / 3698 | dialin · Remote access | USR-08 | 3652 |
| 273 / 3720 | rds · Remote Desktop Services | USR-08 | 3652 |
| 273 / 3745 | spn · Delegation of services | CMP-02, USR-09 | 3652 |
| 273 / 4935 | deniedpass · Password not accepted | OPS-06, USR-05 | 1612, 2466 |
| 273 / 4952 | rename · Rename user | OBJ-02, USR-01 | 2466, 4978 |
| 273 / 4978 | renameok · User renamed | OBJ-02, USR-01 | 4667 |
| 273 / 4996 | protected · Department deletion blocked | OBJ-03, OTH-01 | 3040 |
| 273 / 5016 | treeDel · Deleting a division with content | OBJ-03, OTH-01 | 4667, 5039 |
| 273 / 5039 | treeCheck Confirm subtree deletion | OBJ-03, OPS-01 | 4667, 5059 |
| 273 / 5059 | treeDone · Subtree deleted | OBJ-03, OPS-02 | 4667 |
| 273 / 5077 | reopen · Property properties are now open | OBJ-02 | 798 |
| 273 / 5095 | discard · Save changes before closing? | OBJ-02 | 798, 993, 1080 |
| 273 / 5120 | savefail · Changes not saved | OBJ-02, OBJ-07 | 798, 1080 |
| 273 / 5140 | disable · Disable account? | CMP-03, USR-01 | 2466, 5160 |
| 273 / 5160 | disabled · Account disabled | CMP-03, USR-01 | 2466, 5177 |
| 273 / 5177 | enabled Account enabled | CMP-03, USR-01 | 2466 |
| 273 / 5192 | mixed Mixed selection | NAV-04, OBJ-05 | 4667, 5218 |
| 273 / 5218 | mixedprops Common properties of two objects | OBJ-05 | 5192 |
| 273 / 5238 | inet · Properties inetOrgPerson | OTH-02, OTH-05 | 3110, 4667 |
| 273 / 5266 | groupscope · Changing group scope | GRP-01, GRP-04 | 2741, 2792 |
| 273 / 5289 | partialattr · Attribute value not received | ATT-01, OPS-06 | 3110 |
| 273 / 5307 | unlock · Unblock a user? | USR-05 | 2466, 5327 |
| 273 / 5327 | unlocked · Account unlocked | USR-05 | 2466 |
| 273 / 5612 | orgdoneSmall · Properties of Anna Belyaeva | FND-05, QLT-04, USR-02 | 842, 993, 1080 |
| 273 / 5643 | groupmoreSmall · Group members | GRP-03, GRP-05 | 560, 661, 687 |
| 273 / 7039 | removeone · Remove a member from a group? | GRP-03, GRP-06 | 585, 7062 |
| 273 / 7062 | removedone · Member removed | GRP-03, OPS-02 | 560 |
| 273 / 7080 | noname · Partial names allowed | FND-05 | 585, 687 |
| 273 / 7106 | grouplinks · Group membership and nesting | GRP-02, GRP-04 | 2792 |
| 273 / 7133 | pcmembership Membership WS-5103 | CMP-02, GRP-04, WS-5103 | 2883 |
| 273 / 7154 | oumanager · Department management | OTH-01 | 3040 |
| 273 / 7174 | ouobject · Subdivision object | ATT-05, OTH-01 | 3040 |
| 273 / 7200 | pcpicker · Select join operator | CMP-01, FND-05 | 3332 |
| 273 / 7220 | aclsubject · Select permission subject | ACL-02, FND-05 | 1717 |

### Access and domain

| Page/ID | Frame | Requirements | Transitions |
|---|---|---|---|
| 274 / 1471 | delegate · Delegation of control | ACL-06 | 1491, 1516, 3040 |
| 274 / 1491 | trustee · Selecting delegation recipients | ACL-02, FND-05 | 1471 |
| 274 / 1516 | task · Selection of delegated tasks | ACL-06, ACL-07 | 1471, 1537, 1567 |
| 274 / 1537 | customdel · Custom task | ACL-06, ACL-07 | 1516, 1567 |
| 274 / 1567 | reviewdel · Confirm delegation | ACL-06, ACL-07 | 1516, 1593 |
| 274 / 1593 | delok · Rights delegated | ACL-06, USR-05 | 1612, 1654, 3040 |
| 274 / 1612 | helpreset · Password reset | ACL-06, USR-05 | 1593, 1637 |
| 274 / 1637 | resetok · Password reset | ACL-06, USR-05 | 1593, 1654 |
| 274 / 1654 | helpdenied Reset rejected | ACL-06, USR-05 | 1593 |
| 274 / 1672 | acl · Facility security | ACL-01, ACL-02 | 1717, 1748, 1818, 1838, 1886, 3040, 7341 |
| 274 / 1717 | ace · Record permissions | ACL-01, ACL-02 | 1672, 7220 |
| 274 / 1748 | inherit · Disable inheritance? | ACL-03 | 1672, 1767, 1793 |
| 274 / 1767 | explicit Inheritance disabled | ACL-03 | 1672 |
| 274 / 1793 | removed Inheritance disabled | ACL-03 | 1672 |
| 274 / 1818 | owner · Object owner | ACL-02 | 1672 |
| 274 / 1838 | sacl · Site audit | ACL-04 | 1672, 1857 |
| 274 / 1857 | audit · Audit record | ACL-04 | 1672, 1838 |
| 274 / 1886 | effective Effective access | ACL-05, ACL-08 | 1672 |
| 274 / 3771 | domain · Domain properties | DOM-01, DOM-02 | 400, 3827, 3851, 3912, 4667 |
| 274 / 3803 | domainmenu · Domain actions | DOM-01, SES-01 | 318, 400, 1471, 3771, 4667 |
| 274 / 3827 | fsmo · Operations Masters | DOM-02 | 3771, 4544, 4585, 4626, 7240 |
| 274 / 3851 | dfl · Promote domain level | DOM-03 | 3771, 3874, 7263 |
| 274 / 3874 | dflreview · New level confirmation | DOM-03 | 3771, 3897 |
| 274 / 3897 | dfldone · Domain level increased | DOM-03 | 3771 |
| 274 / 3912 | rsop Resulting policy | DOM-04 | 3771, 3938 |
| 274 / 3938 | rsopout · RSoP tool open | DOM-04 | 3771 |
| 274 / 3956 | rodc Branch controller | CMP-05, ROD-01, ROD-02 | 3771, 3980, 4027, 4134 |
| 274 / 3980 | rodnew · Pre-creation of RODC | ROD-01 | 3956, 4009 |
| 274 / 4009 | rodready · RODC account prepared | ROD-01 | 3956 |
| 274 / 4027 | prp Password Replication Policy | ROD-02, ROD-03 | 3956, 4054, 4072, 4093 |
| 274 / 4054 | prpcheck Resulting policy | ROD-02 | 4027 |
| 274 / 4072 | rodaccounts · Using RODC | ROD-02, ROD-03 | 4027 |
| 274 / 4093 | prepop Pre-populate cache | ROD-03 | 4027, 4116 |
| 274 / 4116 | popdone · Cache is full | ROD-03 | 4027 |
| 274 / 4134 | rodremove · Decommissioning of the controller | DOM-05, ROD-04 | 3956, 4072, 4159 |
| 274 / 4159 | rodreview · Removing RODC metadata | DOM-05, ROD-04 | 3956, 4184 |
| 274 / 4184 | rodgone · Controller metadata removed | DOM-05, ROD-04 | 3771 |
| 274 / 4202 | laps · Windows LAPS | CMP-05, EXT-03, OPS-05 | 2883, 4227, 4242, 7281 |
| 274 / 4227 | lapsdenied · LAPS password access | EXT-03, OPS-05 | 4202 |
| 274 / 4242 | lapsexp · Change LAPS password expiration date | EXT-03 | 4202 |
| 274 / 4264 | bitlocker · BitLocker recovery | CMP-05, EXT-04, OPS-05 | 2883, 4284 |
| 274 / 4284 | bitresult · Recovery keys | EXT-04, OPS-05 | 4264, 4310 |
| 274 / 4310 | bitrecord Recovery recording | EXT-04, OPS-05 | 4284, 7321 |
| 274 / 4331 | extensions · Extension compatibility | EXT-01, EXT-02, EXT-05, EXT-06 | 3771, 4202, 4264 |
| 274 / 4544 | rid Role transfer: RID owner | DOM-02 | 3827, 4567 |
| 274 / 4567 | ridok · Role transferred | DOM-02 | 3827 |
| 274 / 4585 | pdc Role transfer: PDC emulator | DOM-02 | 3827, 4608 |
| 274 / 4608 | pdcok Role transferred | DOM-02 | 3827 |
| 274 / 4626 | infra Role transfer: Infrastructure master | DOM-02 | 3827, 4649 |
| 274 / 4649 | infraok · Role transferred | DOM-02 | 3827 |
| 274 / 5671 | aclSmall · Facility security | ACL-01, ACL-02 | 1717, 1748, 1818, 3040 |
| 274 / 7240 | dsroles Role transfer not available | DOM-02 | 400, 3827 |
| 274 / 7263 | dflblocked · Level up not available | DOM-03 | 3771 |
| 274 / 7281 | lapsshow · Local administrator password | EXT-03, OPS-05 | 2883, 4202, 7306 |
| 274 / 7306 | lapscopied · Password copied | EXT-03, OPS-05 | 2883 |
| 274 / 7321 | bitshow · Recovery password | EXT-04, OPS-05 | 2883, 4310 |
| 274 / 7341 | protection · Protected subject | ACL-08 | 1672 |

### LDAP and scheme

| Page/ID | Frame | Requirements | Transitions |
|---|---|---|---|
| 275 / 1913 | ldap · LDAP browser | LDAP-01, SES-02 | 1952, 2026, 2254, 5521 |
| 275 / 1952 | schema Catalog schema | ATT-01, OTH-05 | 1913, 2002, 2026, 2072, 3110 |
| 275 / 2002 | matching · Matching rules | ATT-01, LDAP-02 | 1952 |
| 275 / 2026 | entry · LDAP entry card | ATT-01, ATT-02 | 1952, 2072, 2330, 2368, 2409, 2444, 7485 |
| 275 / 2072 | add · Create a labAsset entry | OBJ-01, OTH-05 | 1952, 2098 |
| 275 / 2098 | created · Entry created | LDAP-04, OBJ-01 | 1913, 2124 |
| 275 / 2124 | modify Description attribute values | ATT-03, LDAP-05 | 2098, 2152, 2219 |
| 275 / 2152 | constraint Value rejected | ATT-03, LDAP-05 | 2098, 2175 |
| 275 / 2175 | correct Correct value | ATT-03, LDAP-05 | 2098, 2198 |
| 275 / 2198 | ldone · Attribute updated | ATT-03, LDAP-05 | 1913 |
| 275 / 2219 | clear · Clear the entire attribute? | ATT-03, LDAP-05 | 2124, 2239 |
| 275 / 2239 | cleared Attribute cleared | ATT-03, LDAP-05 | 1913 |
| 275 / 2254 | lsearch · LDAP search | FND-01, FND-02 | 1913, 2286 |
| 275 / 2286 | lresult · LDAP search results | FND-06, LDAP-06, QLT-02 | 1913, 2026, 2098, 2312 |
| 275 / 2312 | lmore · LDAP search results | FND-06, LDAP-06, QLT-02 | 1913 |
| 275 / 2330 | compare Attribute comparison | LDAP-07 | 2026, 2350 |
| 275 / 2350 | compared · LDAP Compare result | LDAP-07 | 2026 |
| 275 / 2368 | moddn · Rename or move an entry | LDAP-08, OBJ-02 | 2026, 2391 |
| 275 / 2391 | renamed · Entry DN changed | LDAP-08 | 1913 |
| 275 / 2409 | ldel · Delete LDAP entry? | LDAP-09, OBJ-03 | 2026, 2429 |
| 275 / 2429 | lgone · Entry deleted | LDAP-09 | 1913 |
| 275 / 2444 | binary Binary value | ATT-02 | 2026 |
| 275 / 5521 | lcap · Server capabilities | LDAP-01, SES-02 | 1913, 2254 |
| 275 / 5548 | types Value representation | ATT-02, LDAP-02 | 2444, 3110 |
| 275 / 5706 | entrySmall · LDAP entry card | ATT-01, ATT-02 | 1952, 2072, 2124, 2444 |
| 275 / 7485 | modify07 · Description attribute values | ATT-03, LDAP-05 | 2026, 7513, 7580 |
| 275 / 7513 | constraint07 · Value rejected | ATT-03, LDAP-05 | 2026, 7536 |
| 275 / 7536 | correct07 Correct value | ATT-03, LDAP-05 | 2026, 7559 |
| 275 / 7559 | ldone07 · Attribute updated | ATT-03, LDAP-05 | 1913 |
| 275 / 7580 | clear07 · Clear the entire attribute? | ATT-03, LDAP-05 | 7485, 7600 |
| 275 / 7600 | cleared07 · Attribute cleared | ATT-03, LDAP-05 | 1913 |

## Open comparisons and acceptance

- **FND-02** - Separate options for nested AND/OR/NOT and server-side matching rules.
- **USR-03** - Weekly grid shown. Test the interactive range selection and time zone change in the implementation.
- **USR-08** - A complete set of fields for RDS, Dial-in, COM+ tabs and options for component versions.
- **USR-09** - Selecting specific SPNs and checking the availability of options on the standard.
- **DOM-05** - A separate branch for cleaning the metadata of the DC being written.
- **EXT-05** - Corporate taskpads, commands and tabs for actual inventory.
- **EXT-06** - Functional equivalent extensions for each target platform.
- **QLT-03** - English locale, dark and high-contrast themes, HiDPI.
- **QLT-04** - Complete Tab bypass and Narrator check.
- **GRP-01** — All allowed and prohibited area transformations taking into account membership.
- **ACL-05** - Reconciliation of calculated access on the reference token.
- **NAV-02** — Visibility conditions for each tab and child object types.
- **FND-05** - Dynamically entering arbitrary names and actually returning focus are checked in Slint.
- **OBJ-06** - Composition of applicable cross-domain movements by profile class and capability.

The Windows/RSAT reference build, localizations, schema, and organization extension registry are awaiting inventory. The project does not confirm the operation of enterprise tabs or Linux adapters based on the layout. Separate interfaces ADAC, GPMC, DNS, sites, replication and trusts are within the boundaries of the ToR. Conditional external transitions are counted against installed components.

| TK test | Bench test script | Related requirements |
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

Sources: [TOR](Vetka-ADUC-Spec.md), [roadmap](Vetka-ADUC-Roadmap.md), [UX approved](superpowers/specs/2026-11-27-directory-ux-design.md), [LDAP - RFC 4511](https://www.rfc-editor.org/rfc/rfc4511), [AD range reading](https://learn.microsoft.com/en-us/windows/win32/adsi/attribute-range-retrieval), [AD DS delegation](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/manage/delegation-control-wizard).
