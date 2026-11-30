export const meta = {
  name: "vetka-m6",
  description:
    "M6: domain, DC, RODC, FSMO. Domain properties + DFL/FFL pages; RID/PDC/Infrastructure transfer with confirm (forest roles tracked, not in this milestone); RODC pre-create, PRP (allow/deny cache, cached/Authenticated list), pre-fill cache, RODC decommission wizard branches; metadata cleanup for removed DC (platform mechanism, not plain LDAP delete); cross-domain move in-forest (type, rights, RID-Master both domains). Independent review + docs update. Every agent: GigaChat-4-708B-A41B.",
  whenToUse:
    "M6 milestone, run ONLY after vetka-m5 completes and its commit lands (M5 owns ui/properties/security.rs + app/ports.rs method appends + domain/security.rs + domain/effective_access.rs + domain/adminsd.rs + operations/access.rs/delegate.rs/protect.rs; M6 must not start while M5 writers are live). Closes feature-matrix rows: domain/DC/RODC/FSMO coverage, RODC PRP, metadata cleanup, cross-domain move.",
  phases: [
    { title: "Discovery" },
    { title: "Implement" },
    { title: "Integrate" },
    { title: "Review" },
    { title: "Docs" },
  ],
};

const MODEL = "gigachat/gigachat-708b";
const REPO = "/home/fakelog/Проекты/Vetka";

const CONTRACT = `
AUTHORITATIVE CONTRACT (do NOT deviate). M6 assumes M5 landed (ACL editor + effective access + delegation wizard + AdminSDHolder/SDProp on top of M4 field-coverage/schema-editor/copy-user/verification-harness, themselves on M3 stage2 commit 723e0b4 + consolidated stage1-exit fix 5ae6bb4). M6 must ADD, never revert M5/M4/M3 changes. Cargo gate after integrate: cargo test --workspace --locked --features ldap 0 failures AND cargo fmt --all -- --check exit 0 AND 0 NEW warnings vs the 27 baseline (the consolidated stage1-exit count).

File ownership (hard, within M6 implementers; M5 files are committed by launch time, so M6 may own domain/domain.rs + ui/properties/domain.rs + operations/fsmo.rs etc.; no two M6 implementers share a file):
- A Domain/DFL/FFL + FSMO transfer: src/domain/domain.rs (NEW: DomainProperties/DFL/FFL descriptors) + src/ui/properties/domain.rs (NEW renderer) + src/app/operations/fsmo.rs (NEW: transfer_rid/pdc/infrastructure with confirm naming the target role + forest-roles-tracked-not-this-milestone note) + tests. Do NOT touch domain/security.rs (M5 A), domain/effective_access.rs (M5 B), domain/adminsd.rs (M5 D), operations/access.rs/delegate.rs/protect.rs (M5 A/C/D), domain/schema.rs (M4 B), app/ports.rs schema-editor additions (M4 B — append NEW domain methods only, do not reorder M4/M5 code).
- B RODC: src/domain/rodc.rs (NEW: RODC pre-create descriptor + PRP allow/deny cache + cached/Authenticated list + pre-fill cache) + src/ui/properties/rodc.rs (NEW renderer) + src/app/operations/rodc.rs (NEW: precreate + decommission wizard branches) + tests. Do NOT touch domain/domain.rs (A owns), operations/fsmo.rs (A owns).
- C Metadata cleanup + cross-domain move: src/app/operations/metadata_cleanup.rs (NEW: platform-mechanism metadata cleanup for removed DC, NOT plain LDAP delete) + src/app/operations/cross_domain_move.rs (NEW: in-forest cross-domain move — type, rights, RID-Master both domains) + src/domain/move.rs (NEW move-type descriptor) + tests. Do NOT touch domain/rodc.rs (B owns), ui/properties/domain.rs (A owns).
Integrate/Review/Docs agents: same roles as M5 (fmt + cargo test --workspace --locked --features ldap 0 failures, no NEW warnings vs 27; independent defect report with file:line/evidence/severity/consequence/fix; progress.md M6 DONE + feature-matrix domain/DC/RODC/FSMO rows + roadmap M6 line; handoff next stage = M7).`;

phase("Discovery");
const discovery = await agent(
  `Read the Vetka repo at ${REPO} AFTER M5 landed (git log --oneline -6; git diff HEAD --stat; then map the M6 surface): src/domain/domain.rs if present, src/ui/properties/domain.rs if present, src/app/operations/fsmo.rs if present, src/domain/rodc.rs if present, src/app/operations/rodc.rs + metadata_cleanup.rs + cross_domain_move.rs if present, src/domain/move.rs if present, src/app/ports.rs (M4/M5 additions — append M6 methods as NEW, do not reorder). Return concise TEXT (not JSON): what already exists for each of the three M6 jobs (A domain/DFL/FFL+FSMO transfer, B RODC+PRP+decommission, C metadata cleanup+cross-domain move) and the exact edit points + which ObjectKinds/domain pages lack coverage. Do not edit anything.`,
  { label: "discovery", phase: "Discovery", model: MODEL },
);

log("m6 discovery: " + (typeof discovery === "string" ? discovery.slice(0, 500) : JSON.stringify(discovery).slice(0, 500)));

phase("Implement");
const implement = await parallel([
  () =>
    agent(
      `Vetka M6 - YOUR FILES: src/domain/domain.rs (NEW) + src/ui/properties/domain.rs (NEW renderer) + src/app/operations/fsmo.rs (NEW transfer_rid/pdc/infrastructure with confirm naming target role) + tests. ${CONTRACT} Step 0: git log --oneline -3 && git diff HEAD --stat; preserve M5 (never revert). Task: domain properties + DFL/FFL pages; RID/PDC/Infrastructure transfer with confirm message naming the target role (forest roles — Schema/Domain-Naming masters — tracked and surfaced as not-in-this-milestone, never silently dropped). Tests: fsmo transfer confirm string contains the role name; DFL/FFL descriptors round-trip through the editor on a demo domain entry. Do NOT touch domain/security.rs (M5 A), domain/effective_access.rs (M5 B), domain/adminsd.rs (M5 D), operations/access.rs/delegate.rs/protect.rs (M5 A/C/D), domain/schema.rs (M4 B). Return: cargo test -p vetka --lib domain::domain + app::operations::fsmo result lines.`,
      { label: "impl-domain-fsmo", phase: "Implement", model: MODEL },
    ),
  () =>
    agent(
      `Vetka M6 - YOUR FILES: src/domain/rodc.rs (NEW: pre-create + PRP allow/deny cache + cached/Authenticated list + pre-fill cache) + src/ui/properties/rodc.rs (NEW renderer) + src/app/operations/rodc.rs (NEW: precreate + decommission wizard branches) + tests. ${CONTRACT} Step 0: git status; preserve M5. Task: RODC pre-create descriptor; PRP allow/deny cache entries + cached/Authenticated list; pre-fill cache; RODC decommission wizard branches (not a plain delete). Tests: rodc precreate yields a distinct RODC object; PRP deny entry blocks a simulated read on a demo RODC; decommission wizard branch emits the expected staged effect. Do NOT touch domain/domain.rs (A owns), operations/fsmo.rs (A owns), operations/metadata_cleanup.rs + cross_domain_move.rs (C owns). Return: cargo test -p vetka --lib domain::rodc + app::operations::rodc result lines.`,
      { label: "impl-rodc", phase: "Implement", model: MODEL },
    ),
  () =>
    agent(
      `Vetka M6 - YOUR FILES: src/app/operations/metadata_cleanup.rs (NEW: platform-mechanism metadata cleanup for removed DC, NOT plain LDAP delete) + src/app/operations/cross_domain_move.rs (NEW: in-forest cross-domain move — type, rights, RID-Master both domains) + src/domain/move.rs (NEW move-type descriptor) + tests. ${CONTRACT} Step 0: git status; preserve M5. Task: metadata cleanup uses the platform mechanism (assert it is not a bare LDAP delete); cross-domain move carries type + rights + RID-Master both domains. Tests: metadata_cleanup on a removed-DC demo entry does not call a plain delete (assert the platform path is taken); cross_domain_move resolves RID-Master for both source and target domain. Do NOT touch domain/rodc.rs (B owns), ui/properties/domain.rs (A owns). Return: cargo test -p vetka --lib app::operations::metadata_cleanup + app::operations::cross_domain_move result lines.`,
      { label: "impl-metadata-crossdomain", phase: "Implement", model: MODEL },
    ),
]);

phase("Integrate");
const integrate = await agent(
  `You are the Vetka M6 Integrate agent. ${CONTRACT} The three M6 implementers (domain/DFL/FFL+FSMO, RODC+PRP+decommission, metadata-cleanup+cross-domain-move) have finished editing in your shared worktree. Steps: (1) git status --short --untracked-files=all; if any file is owned by two implementers AND shows conflict markers (<<<<<<< / ======= / >>>>>>>), resolve by keeping M5 content intact and merging M6 additions; if unresolvable, report the file. (2) cargo fmt --all. (3) cargo test --workspace --locked --features ldap — paste the final 'test result:' lines for every binary and the FAIL count. (4) cargo check --workspace --locked --features ldap and count '^warning:' lines; confirm <=27 (the consolidated stage1-exit baseline) i.e. 0 new warnings; if a new dead-code warning appears on an M6-added symbol, wire its demo path or #[allow(dead_code)] with a comment. (5) git add -A && git commit (message: 'm6: domain/DFL/FFL+FSMO transfer, RODC+PRP+decommission, metadata cleanup + cross-domain move; N tests green, 0 new warnings vs 27'). (6) If tests fail or a new warning persists, fix the defect yourself in this same step (edit -> fmt -> cargo test -> cargo check) and re-commit; do not leave a red tree. Return one paragraph: conflicts found/resolved, the final test result lines, the warning count vs 27, and the commit hash.`,
  { label: "integrate", phase: "Integrate", model: MODEL },
);

phase("Review");
const review = await agent(
  `You are the Vetka M6 independent Review agent. You are NOT one of the implementers. ${CONTRACT} Verify on the landed tree (git show HEAD --stat + full diff of the M6 commit, cargo test --workspace --locked --features ldap, cargo fmt --all -- --check, cargo check warning count vs 27). Produce a defect report: for each defect give (a) file:line, (b) objective evidence (command output / diff line / test name), (c) severity (major/minor), (d) consequence, (e) exact fix. Check specifically: (1) M5 changes survived (ACL editor, effective access w/ limitations, delegation wizard built-in+custom, AdminSDHolder refusal surfaced w/ principal name) — nothing reverted; (2) FSMO transfer confirm names the target role and forest roles are surfaced as not-in-this-milestone (not silently dropped); (3) metadata cleanup is the platform mechanism, not a plain LDAP delete (asserted in test); (4) cross-domain move resolves RID-Master both domains; (5) RODC decommission is a wizard branch not a plain delete; (6) 0 new warnings vs 27; (7) fmt exit 0. Also note anything owed-but-missing. Return the report as TEXT (defect list + verdict: pass / pass-with-minor / fail). Do not edit files.`,
  { label: "review", phase: "Review", model: MODEL },
);

phase("Docs");
const docs = await agent(
  `You are the Vetka M6 Docs agent (docs only, no source). ${CONTRACT} After the M6 Integrate finale lands the commit and after the independent Review, update the docs against the captured M5 baseline: (1) docs/development/progress.md — M6 section header 'DONE' with the commit hash, demo-qualified vs lab-gated wording (domain/DFL/FFL/RODC/PRP/metadata-cleanup/cross-domain-move demo-qualified; real-DC FSMO transfer still lab-gated -> partial); keep M1-M5 rows as-is. (2) docs/product/feature-matrix.md — set M6 rows (domain/DC/RODC/FSMO, RODC PRP, metadata cleanup, cross-domain move) to done-demo / partial-lab-gated; keep M5 rows as M5 landed them. (3) docs/development/roadmap.md — M6 line status; M7 remains next stage. (4) docs/development/handoff.md — next stage = M7 (Extensions & platforms). Return the three file paths + exact lines changed. Do not touch source.`,
  { label: "docs", phase: "Docs", model: MODEL },
);

return { phase: "done", discovery: discovery.slice(0, 300), implement: implement.map(r => typeof r === "string" ? r.slice(0, 80) : "ok"), integrate: typeof integrate === "string" ? integrate.slice(0, 500) : "ok", review: typeof review === "string" ? review.slice(0, 500) : "ok", docs: typeof docs === "string" ? docs.slice(0, 300) : "ok" };