You own the AdminSDHolder / SDProp part of M5. Read AGENTS.md, the M5
contract in .opencode/workflows/vetka-m5.js and the M5 recovery notes in
docs/development/HANDOFF.md. Read the baseline capture output and verify that
the M4 gate-closure commit is on the current tree before editing.
Activate the relevant project skills via the native use_skill tool.

Inspect the already-landed code in src/domain/adminsd.rs and
src/app/operations/protect.rs. Repair gaps in those two files only. A refused
edit must surface a typed error naming the protected principal. Report any
UI or ACL integration gap to the later implementer who owns that file. Verify
both protected and ordinary demo paths using existing tests. Use only the
local demo or isolated test doubles. Do not edit the workflow or create a
gate-closure commit. Report exact evidence and remaining gaps in English.
