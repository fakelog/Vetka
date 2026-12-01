# AGENTS.md — Vetka project-level engineering rules (Fabro pipeline)

Project: Vetka — Rust/Slint desktop ADUC-replacement. Milestones M0–M4 landed
and verified; M5 gate is open (owed); M6–M9 staged, launched only after the
prior milestone's gate closes and its commit lands. This file is the
project-level contract layer; the per-milestone scope lives in
`.fabro/workflows/production/prompts/m{N}-launch.md` and
`.fabro/migration-state.md` / `docs/development/HANDOFF.md`.

## 1. Milestone sequencing and dependency gates
- Milestones run **strictly sequentially**: M5 → M6 → M7 → M8 → M9. The production graph
  (`.fabro/workflows/production/workflow.fabro`) imports the shared milestone
  graph at parse time so every phase sees the same run checkout.
- A milestone may start ONLY after the prior milestone's **gate-closure commit**
  landed on the tree. The dependency checkpoint is resolved at runtime
  (`capture-baseline.sh` resolves the prior `<milestone>: …tests green, 0 new warnings vs 27`
  commit subject over real git history — never a placeholder short hash). If no
  landed commit matches, the baseline capture fails honestly.
- Each milestone **ADDs, never reverts** earlier milestone content. File
  ownership is hard: no two implementers in one milestone share a file; later
  milestones only **append NEW methods** to `src/app/ports.rs`, never reorder
  earlier code.

## 2. Cargo gate (identical for every milestone)
Run on the final tree of each milestone:
- `cargo fmt --all -- --check` → exit 0.
- `cargo check --workspace --locked --features ldap` → exit 0, 0 `error:` lines,
  `^warning:` count ≤ the accepted M4 aggregate baseline (27).
- `cargo test --workspace --locked --features ldap` → exit 0, 0 failed tests.
The `cargo-gate.sh` script additionally compares **warning identities**, not
just the aggregate count: every real current warning must be present in the
preserved M4 identity file `cargo-gate-baseline.txt` (the M4 accepted baseline
is preserved verbatim and is never overwritten by the gate). A newly introduced
warning identity fails the gate even when the aggregate count is still ≤ 27.
Skipped/ignored tests are reported distinctly and are **never** counted as
passed. Cargo exit codes are propagated, never masked (a compile error fails
the gate even with no `test result:` line).
The M4 baseline is the accepted set; 0 new warnings vs 27 is the DoD. Never
silently accept newly introduced warnings.

## 3. Independent review and repair verification
- Every milestone has an **independent Review** (not implementer self-sign-off).
- Every **review repair** triggers BOTH (a) deterministic build & test
  verification (`cargo-verify.sh` — fmt clean, 0 compile errors, 0 test
  failures; skipped/ignored distinct) AND (b) an independent **re-review**
  (the repair → cargo-verify → review loop in `milestone.fabro` is bounded:
  `review_repair.max_visits=3`, `cargo_verify.max_visits=4`). A repair that
  cannot be fixed without touching another owner's file or reverting prior
  work is reported as owed with evidence — never faked as a pass.
- Final cross-milestone review verifies the commit chain order, no reversions,
  the cargo gate evidence, the inward layer boundary, and the M9 DoD closure.

## 4. Architecture / layer boundary
- **Inward layer boundary**: `src/ui/properties/*` must not depend on `domain`.
  (The M5 `effective_access.rs` boundary violation is the known red and must
  be cleared as part of M5 gate closure.)
- Out of scope (separate products, must NOT be started): GPO editor, DNS, sites
  & replication, forest trusts, Entra ID, MECM console, AD Recycle Bin /
  fine-grained password policies.

## 5. Environment gating and acceptance
- No display/wayland → UI verified by tests, not a window.
- No lab DC → `VETKA_LDAP_URL` (and `VETKA_LDAP_BIND`) gated tests **skip, not
  fail**. Never report a skipped test as passed.
- Model `gigachat/gigachat-708b` for all agents.
- M9 closes the overall M3→M9 Definition of Done: pilot observation → delegated
  ops in pilot OUs → wider rollout; every RSAT fallback logged with reason;
  ≥10 working days in pilot (weekends excluded, stub-overridable); all approved
  daily tasks done in Vetka; zero open mandatory ADUC walkthroughs for the
  claimed profile; signed T24 (demo-path signature marker, no real key).
- **External pilot acceptance cannot be completed automatically.** Real-DC
  effective access, Kerberos, and lab LDAP parts stay lab-gated; report them
  honestly as `partial`/`missing`, never as done.

## 6. Skill activation
- Project skills live in `.fabro/skills/<name>/SKILL.md` (flat namespace) plus
  the global `~/.fabro/skills/` superpowers namespace. Relevant skills must be
  **activated via the native `use_skill` tool** when their description matches —
  merely being installed/listed is not activation. Skill descriptions carry
  triggers only (never a workflow summary) so agents read the body.

## 7. Security surface
- Secrets, credentials, bind DNs, privileged writes, refusal paths, env gating
  (`inert-until-gated` providers) are handled per the `vetka-security-engineering`
  skill. Refusals are never silent (e.g. AdminSDHolder/SDProp edits are refused
  and the principal is named). No credential or secret is ever exposed or logged.

## 8. Context hygiene
- Prefer authoritative references over restating requirements (point at
  `.fabro/migration-state.md`, `docs/development/HANDOFF.md`, `progress.md`,
  `feature-matrix.md`, `roadmap.md`). Compact fidelity; no forced `@skills/`
  loading; avoid redundant discovery and repeated file reads.

## 9. Fresh production sessions
At entry to every production agent stage, read the assigned role prompt and
the milestone Discovery assignment. For a recovery attempt, inspect
`git status --short --untracked-files=all` and `git diff HEAD -- <owned paths>`
(includes staged and unstaged edits), then read newly created owned files.
Compare implementation and tests with the original acceptance criteria. Resume
only the outstanding work on this checkout. Never restore/reset/clean a failed
attempt. Recovery classifiers report transport diagnostics only. A successful
agent completion still requires the ordinary independent review and gates.
A recovery command records HEAD, Git status and the complete tracked diff in
the private `vetka-recovery/<run-id>/<stage>-<attempt>-*` directory under the
checkout's Git directory. Read the latest handoff for your stage and compare
it with the live tree before editing. Untracked files remain in place.
After Discovery, for a milestone assignment, use the completed Discovery report in the prompt
or in `$(git rev-parse --absolute-git-dir)/vetka-recovery/<milestone>-discovery.md`.
Stop if neither contains the current milestone's verified dependency and ownership.

Semantic Code Intelligence — Serena MCP
Prefer Serena MCP for semantic source-code exploration and editing.
Use symbol-level navigation before reading complete source files.
Find symbol definitions and references before modifying public interfaces.
Use semantic editing for functions, methods, structs, traits and implementations.
Prefer semantic rename operations over textual replacements.
Verify affected references after each structural modification.
Use standard file tools for Slint, TOML, Markdown and unsupported languages when necessary.
Verify that Serena operates on the active Git working tree.
Never bypass file ownership, architectural boundaries or mandatory quality gates.
If Serena is unavailable, fall back to built-in tools without blocking the workflow.
Preserve all existing user changes.


## Token-efficient command execution — RTK

Use RTK for routine shell commands whenever available.

Preferred commands:
- rtk git status
- rtk git diff
- rtk git log
- rtk cargo check
- rtk cargo test
- rtk ls
- rtk find
- rtk grep

Prefer Serena MCP for semantic source-code exploration and editing.

Use unfiltered command output when:
- Investigating compilation or runtime failures.
- Performing security reviews.
- Executing mandatory Quality Gates.
- Collecting acceptance evidence.
- RTK output is insufficient for diagnosis.

Never modify mandatory gate scripts to filter their output.

If RTK is unavailable, fall back to standard commands.
