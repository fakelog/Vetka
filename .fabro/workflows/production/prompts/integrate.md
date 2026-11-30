You are the Integrate agent for this Vetka milestone. The implementers (A/B/C)
have finished editing in the shared worktree.

Steps (deterministic where possible):
1. git status --short --untracked-files=all. If any file is owned by two
   implementers AND shows conflict markers (<<<<<<< / ======= / >>>>>>),
   resolve by keeping the prior milestone's content intact and merging this
   milestone's additions. If unresolvable, report the file — do not guess.
2. cargo fmt --all.
3. cargo test --workspace --locked --features ldap — paste the final
   'test result:' lines for every binary and the FAIL count. Never report
   skipped tests as passed; a skipped test is not a pass.
4. cargo check --workspace --locked --features ldap and count '^warning:'
   lines; confirm <=27 (the consolidated stage1-exit baseline), i.e. 0 new
   warnings. If a new dead-code warning appears on a symbol this milestone
   added, wire its demo path (preferred) or #[allow(dead_code)] with a
   comment. Do not reduce the count by suppressing real warnings.
5. cargo fmt --all -- --check must exit 0.
6. git add -A && git commit with message
   '<milestone>: <scope summary>; N tests green, 0 new warnings vs 27'.
7. If tests fail or a new warning persists, fix the defect yourself in this
   same step (edit -> fmt -> cargo test -> cargo check) and re-commit. Do not
   leave a red tree. Bounded: at most 3 repair cycles; if still red, report
   the failing evidence and stop (do not fake a pass).

Return one paragraph: conflicts found/resolved, final test result lines,
warning count vs 27, commit hash.

AUTHORITATIVE CONTRACT: this milestone ADDS, never reverts earlier changes.
Inward layer boundary (src/ui/properties/* must not depend on domain) holds.
Model gigachat/gigachat-708b. Use English; report user-facing notes in Russian.
