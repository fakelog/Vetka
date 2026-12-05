# Vetka - ADUC replacement roadmap

Revision 1.1 from 11/20/2026 · Plan from the existing Rust/Slint frame to industrial operation · Foundation - [Vetka technical specifications](Vetka-ADUC-Spec.md).

## What will be ready and when

**First demo checkpoint.** Operators run through the console workflows using the offline directory. AD integration begins after the full interface for the selected profile has been reviewed. **First help desk checkpoint.** An operator can find and unlock a user, reset a password within the delegated OU, and verify that the same action is refused outside that OU. **ADUC replacement readiness.** Verify every command in the selected profile, including permission checks, domain controller behavior, and the organization’s extensions.

| Checkpoint | Minimum for issuing to users | Acceptable use |
|---|---|---|
| Interface on demo data, up to M1 | All applicable commands, cards, and benchmark masters are available for review in an offline session. | Evaluation of the interface by the operator. |
| Read, after M2 | Domain and DC are visible, tree and search reflect real rights, GC works in two domains. | Laboratory, then observation in the pilot OU under a reading account. |
| Pilot help desk, after M3 | Create/search, password and unlock, direct memberships, correct partial error, log. | Limited operator group and consistent OUs. Participants have a working path back to RSAT. |
| Candidate for the administrator’s workplace, after M4–M8 | Specialized pages, ACLs, domain commands, conditional components, and environment matrix are closed. | Pilot on real missions. The sheet shows which profiles are ready for final acceptance. |
| Industrial release, after M9 | Signed package, protocol, and no open applicable scripts for the stated platform/suite. | Phased replacement of ADUC in departments whose profile has been adopted. |

### Basis of assessment

The estimates below are calendar weeks per stage with an available stand. Assuming two developers (Rust/protocols and Slint/platforms), a full-time test engineer, an AD administrator with regular access to the bench, and a delivery specialist at the release stages. The beginning is counted from the provision of the stand and reference station. This is a preliminary range, without measuring team performance. The term of corporate extensions beyond the first standard set is specified after their inventory.

The original M0–M9 plan allocated **42–71 weeks** before the UI became a separate phase. The help desk pilot was originally estimated at **15–23 weeks** from kickoff (M0–M3). Update these estimates after inventorying the screens and measuring implementation speed. M4–M7 can overlap only when staff and isolated test environments are available. Set a separate date for full Fedora parity after checking system dependencies. At the time of this estimate, no stage had been declared complete.

## Stages, dependencies and exit criteria

| Stage and assessment | Dependency/Leader | What to implement or prepare | How the stage closes |
|---|---|---|---|
| **M0. Standard and stand · 2–3 weeks.** | Start / AD and QA Administrator | Capture Windows/RSAT, Fedora, DC, DFL/FFL versions, locale, RU/EN, policy settings and real extensions. Expand the recoverable forest, second domain, roles, and fixtures. Bypass the UI of pure RSAT and corporate station using REF-02. Highlight daily pilot scenarios. | A profile passport, a completed “action → result → test” sheet, control objects, and a way to reproduce the state are available. Unknown extensions are listed with their owners. T01. |
| **Interface based on demo data** | Start with existing technical specifications, check for completeness according to REF-02 from M0 / UI and QA | Implement the sequence of screens below. Fill a single directory in memory, connect forms, commands and states to it. | From the main window, each applicable UI line in the statement is played. The roles and outcomes of operations on fixtures were tested. |
| **M1. Connection and technical risks · 4–6 weeks** | Tested demo interface and M0 / directory developer | Implement session, DC discovery, RootDSE, Windows SSO and Fedora Kerberos, manual connection, TLS/signing/CBT over fabric. In the task removed from the GUI, read one real object. Use prototypes to test secure editing of a single part of the DACL, the platform capability of Effective Access, and one enterprise component. | The actual domain, DC and object are available from the work window of both target OSes. Policy failure, exit and absence of secrets in diagnostics were checked. There is a solution for providers and a list of blockers by platform. T02 and minimum T03/T12/T17. |
| **M2. Reading catalog · 4–6 weeks** | M1 / UI and catalog developers | Tree, views, pagination, diagram, reading card, Find and selection dialog, saved queries and XML, export. Separate GC search and object readout into DC. Start accessibility test and p95 measurement. | The operator finds the desired user or PC among those of the same name, sees another domain and distinguishes incomplete data. Import/export verified by this ADUC; delay and cancellation experienced. T03, T09, reading T11/T20/T21. |
| **M3. Recording and pilot help desk · 5–8 weeks**  | M2 / Directory Developer and AD Administrator | Contract of records, journal, DC binding, conflicts and unknown outcome. Creation, basic properties, moving, password reset, unlocking, computers and basic groups. Change membership by one value, report bulk operation and check protected OU. | Operator tasks in own and foreign OUs have been completed. The group of 5,001 members retained all other people's connections. The SAP test group received only selected PCs. The pilot receives an installation package and a list of open functions. T04, basic T05–T08, T18–T19. |
| **M4. Other objects and properties · 4–7 weeks.** | M3 / UI and QA developer | Complete user, group, computer, OU, contact, inetOrgPerson and published resource card fields. Copying, templates, specialized tabs, attribute editor types and syntaxes, mixed selection. Check side effects of profile and home folder. | Each inventory field under these classes has a test and result for a positive case and an applicable negative case. There is a two-way check “write in Vetka → open in ADUC” and vice versa. T05, T08, T10–T11, T13, part of T23. |
| **M5. Access rights and delegation · 6–10 weeks**  | M1 and M3 Writer / Catalog Developer, QA, AD Administrator | Full owner/DACL/SACL editor, inheritance, object ACEs, Effective Access, native and custom Delegation of Control templates. Bring delete protection and checkboxes with associated ACL changes. | The semantics of descriptors and real actions are compared. Unknown ACEs are retained; an operator without access to a SACL safely changes an authorized DACL. T12 connected T04/T10/T18. |
| **M6. Domain, DC and RODC · 5-9 weeks** | M1, M3 and dedicated consumable forest/AD admin and directory developer | FSMO Owners/Transfer, DFL, RODC Preparation, PRP, DC Output Assigned Actions, Special Wizards, Verify Cross-Domain Moves and Policy Integrations. | For each dangerous operation, the before/after state and proof of the result outside Vetka are saved. Unreachable role holder, level change prohibited, and RODC with cache disabled produce the expected failure. T14–T15, T23. |
| **M7. Extensions and Platforms 6-12 weeks** | M0 inventory, M1 prototype, M2 cards and required M3/M5 records / platform developer | Make Windows LAPS, BitLocker, system and enterprise extensions mandatory. Complete everyone's challenge on Windows and Fedora. For platform gaps, select an implementation and recalculate the volume before declaring parity. | For each extension, versions, platforms and a real-life tested scenario are indicated. A component failure does not interrupt Vetka's operation. For open space extensions, the E/L profile remains in development. T13, T16–T17. |
| **M8. Graduate Candidate · 4–6 weeks**  | All required profile capabilities from M2–M7 / QA and delivery engineer | Complete matrix of versions and roles, load, availability, localization, diagnostics, enterprise configuration, Windows/Fedora offline packages, upgrade and return. Repeat the comparison with the standard on clean machines. | All applicable T01-T23 green for candidate, individual REF-02 line tests presented. There is no data loss, secrets exposed, false success writes, or blocking discrepancies. |
| **M9. Pilot and replacement · 2–4 weeks.** | M8 Profile Specific/Product Owner, Support and AD Administrator | First observation, then delegated operations in pilot OUs, then expansion of coverage. Record each call to RSAT and the reason. Prepare operation and acceptance by departments. | In the pilot for at least 10 working days. All approved daily tasks were completed in Vetka; there were zero unclosed mandatory workarounds through ADUC. Rare domain actions are accepted using bench protocols. Signed T24. |

## Interface implementation order

We begin development on an offline directory. For the first screen there are enough examples from the technical specifications. At the same time, we are updating the REF-02 list at the reference stations. This allows you to identify tabs and commands that depend on your organization's installed extensions.

| Queue | What should an operator be able to do during a demo session? |
|---|---|
| 1. Shell and View | Open a session, navigate to the domain and nested OUs, find the user by name, open properties, change the description and see it when opened again. Close the session and return to the initial data. |
| 2. Navigation and session | Go through the connection forms and change the domain, DC and user. Use tree, table columns, advanced view, history, Find, saved queries, object selection and export. |
| 3. Working with objects | Complete create, copy, move, rename and delete. Fill out the cards of all classes from the technical specifications, select several objects, check membership, password and unlocking on educational records. |
| 4. Administration | Complete Attribute Editor, Rights and Inheritance, Effective Access, Delegation Wizard, Domain Commands, FSMO and RODC. Test the LAPS, BitLocker, and required extensions tabs using synthetic examples. |
| 5. Completeness check | For each applicable REF-02 line, specify the path from the main window. Check for empty selections, loading, cancel, unavailable, rights denied, conflict and partial result. Repeat basic scripts from the keyboard, on Windows and Fedora. |

### Provider boundary

Slint renders view models and passes user actions to the Rust controller. The controller converts directory entries into strings and cards. Reading and editing contracts operate on object identifiers and subject operations. The first provider stores the state in memory for the duration of the demo session.

We add a separate contract when a stand-alone operation appears, such as checking rights or managing membership. When connecting external sources, the session reports the available capabilities. Transport, authentication, attribute encoding, and protocol-specific features belong to the adapter. Network requests are executed outside the GUI and the result is delivered to the active session. We show the differences in capabilities in the corresponding command or card. Multiple protocols can handle different operations within a single session.

### First integration after demo phase

On one test DC, open the same path to the user, read RootDSE, DN, GUID and displayName and check with ADUC. Then associate the description change form with the real record, re-read the value on the same DC and reproduce the failure in the neighboring OU. Connect the remaining operations according to M1–M9 and their acceptance criteria.

## Work tracing to technical specifications

The owner of the range is also responsible for negative cases. The M0 sheet details the mapping down to a specific button, field, branch, and test fixture.

| Requirements group | Main implementation stage → acceptance | Verifiable certificate |
|---|---|---|
| REF-01–04 | M0 → M8/M9 | Assembly passport, two statements and a report on composition changes. |
| SES-01–07 | M1 → M2/M8 | Session information, secure connections, failure, change DC and user. |
| NAV-01–06, FND-01–06 | M2 → M8 | Tree snapshot, two domains, XML from RSAT and verifiable export result. |
| OBJ-01–07, USR-01–09 | M3/M4 → M6/M8 | Data and side effects before/after, negative cases and cross-domain actions. |
| GRP-01–06, CMP-01–05 | M3/M4 → M8 | Complete list of connections, parallel changes, real connection/reset of the test machine. |
| OTH-01–05, ATT-01–05 | M4 → M8 | Schema classes, technical and application properties, syntaxes and binary data. |
| ACL-01–08 | M5 → M8 | Parsing descriptors, control subjects and actually allowed actions. |
| DOM-01–05, ROD-01–04 | M6 → M8 | Status of role owners, PRP, domain level and metadata on the consumable stand. |
| EXT-01–06 | M0/M1/M7 → M8/M9 | Inventory, executable scripts for each required extension, and individual platform results. |
| OPS-01–07 | M1/M3/M8 → M9 | Protect records and secrets, logs, signed packets and operational protocol. |
| QLT-01–08 | M2–M8 → M9 | p95, accessibility tests, localization, installation, documentation and release protocol. |

## Decisions affecting the calendar

| What is being revealed | When / who decides | How the plan changes |
|---|---|---|
| Precise RSAT build, Fedora and DC target versions, DFL/FFL, locales and mandatory stations | M0 / product owner and AD | Form signed profiles. For each added combination, a set of repeated checks is assigned. |
| Platform path for authentication, CBT, Effective Access, LAPS and extensions | M1 Prototypes / Platform Developer and AD | The native implementation is confirmed or a gap and a separate assessment are recorded. Dependency on the Windows host requires a customer decision. |
| Scale and cost of corporate tabs | M0, M7 clarification / extension owners | Each required package is assigned a version, script, supported OS, owner, and rating. An unknown package is not considered ready. |
| Real directory limits and delays, target user skills | M2 and M3 / QA and help desk | A profile of real-world delays, group sizes, and most common tasks is added to the target bench. The p95 planned budget changes only with a recorded justification. |
| Operation inside a closed loop | M0, M8 Release / Deployment Service | Selects the Windows package format, signing certificate, RPM delivery method, log policy, and update rules. |

## Transfer into operation

There are four parties responsible for each release. The developer submits the build, changes and a list of providers. QA transmits a matrix of profiles with individual evidence. The AD administrator confirms rights, change semantics, and the result of special operations. The maintenance service accepts the package, a method for logging errors, and reverting to a previous version. The Product Owner announces only those platforms and extension bundles that pass their criteria.

When the pilot stops, further propagation of the packet stops, operators return to the standard console, and unknown record outcomes are verified on the appropriate DC. Checking in an application does not undo changes to the directory that have already been committed. To correct such changes, the AD owner makes a separate decision on specific objects.
