Identify the active milestone with:
`bash .fabro/workflows/production/scripts/capture-baseline.sh --active`.
Run the same script with that milestone ID to verify its dependency on HEAD.
If either command fails, report the blocker with evidence.

Read AGENTS.md, docs/development/HANDOFF.md, the relevant rows in
docs/development/progress.md and docs/product/feature-matrix.md, and the
matching .fabro/workflows/production/prompts/<milestone>-launch.md and
.opencode/workflows/vetka-<milestone>.js for scope and file ownership.
Activate matching project skills via the native use_skill tool.

Record the verified dependency SHA, outstanding acceptance criteria, and an
exact disjoint file assignment for A, B and C. M5's separate AdminSDHolder
implementer owns its two files. Assign shared integration files to Integrate.
Later milestones may append new port methods without reordering earlier code.
List demo-testable and lab-gated criteria with the expected evidence.
Do not edit files. Use English.

For recovery, save the final file assignment and acceptance criteria verbatim
under the checkout's Git directory in vetka-recovery/<active-milestone>-discovery.md
before returning the same report. This private handoff is outside the worktree.
