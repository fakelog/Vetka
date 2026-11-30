export const meta = {
  name: "vetka-m5",
  description:
    "M5: ACL, delegation, effective permissions. Owner/DACL/SACL editor (independent parts), inheritance enable/disable/convert/propagate, object/attribute ACEs, property sets, validated writes, control access rights; Effective Access with equivalent semantics + shown limitations; Delegation of Control wizard (built-in templates + custom task); protected principals / AdminSDHolder / SDProp — no hidden bypass (UI reports refusal, never a silent AdminSDHolder edit). Independent review + docs update. Every agent: GigaChat-4-708B-A41B.",
  whenToUse:
    "M5 milestone, run ONLY after vetka-m4 completes and its commit lands (M4 owns ui/properties/*, app/ports.rs, domain/schema.rs, operations/copy.rs, app/verification.rs — M5 must not start while M4 writers are live). Closes feature-matrix rows: ACL editor, effective access, delegation wizard, AdminSDHolder/SDProp protection. M4 is the active producing phase; M5 launches after M4 lands.",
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
AUTHORITATIVE CONTRACT (do NOT deviate). M5 assumes M4 landed (field coverage + schema-driven attribute editor + copy-user template + write→ADUC harness on top of M3 stage2 commit 723e0b4 and the consolidated stage1-exit fix 5ae6bb4). M5 must ADD, never revert M4/M3 changes. Cargo gate after integrate: cargo test --workspace --locked --features ldap 0 failures AND cargo fmt --all -- --check exit 0 AND 0 NEW warnings vs the 27 baseline (the consolidated stage1-exit count).

File ownership (hard, within M5 implementers — M4 files are committed by launch time, so M5 may own ui/properties/security.rs etc.; no two M5 implementers share a file):
- A ACL editor: src/domain/security.rs (SecurityDescriptor/ACE/Owner/DACL/SACL descriptors) + src/ui/properties/security.rs (the Owner/DACL/SACL tab renderer) + src/app/operations/access.rs (NEW: apply_owner/apply_dacl/apply_sacl write commands) + tests. Inheritance enable/disable/convert/propagate, object vs attribute ACEs, property sets, validated writes, control access rights. Do NOT touch src/domain/schema.rs (M4 B owns), src/app/operations/copy.rs (M4 C owns), src/app/verification.rs (M4 D owns), src/app/search (M3 A owns), src/infra/ldap write impls (M3 C owns).
- B Effective Access: src/domain/effective_access.rs (existing calculate_effective_access dead method — make it live with equivalent-semantics impl) + src/ui/properties/effective_access.rs renderer + src/app/ports.rs EffectiveAccess port (M4 B owns ports.rs schema-editor additions only; add a NEW method, do not modify M4's schema-editor code). Show limitations explicitly. Do NOT touch ui/properties/security.rs (A owns), operations/access.rs (A owns).
- C Delegation wizard: src/ui/dialogs/delegation.rs (NEW) + src/app/operations/delegate.rs (NEW: built-in templates + custom task) + src/domain/delegation.rs (NEW template descriptors) + tests. Do NOT touch domain/security.rs (A owns), domain/effective_access.rs (B owns).
- D AdminSDHolder/SDProp protection: src/domain/adminsd.rs (NEW: protected-principal set + SDProp refusal) + src/app/operations/protect.rs (NEW: refuse-silent-AdminSDHolder-edit path) + UI refusal path in src/ui/properties/security.rs is A-owned → D only reports refusal through a returned AppEffect that A's renderer surfaces; D must NOT edit A's file. Tests: an AdminSDHolder/protected-principal write is refused and the refusal is surfaced to the UI (never silent). Do NOT touch domain/security.rs, operations/access.rs (A owns).
Integrate/Review/Docs agents: same roles as M4 (fmt + cargo test --workspace --locked --features ldap 0 failures, no NEW warnings vs 27; independent defect report with file:line/evidence/severity/consequence/fix; progress.md M5 DONE + feature-matrix ACL/effective-access/delegation/AdminSDHolder rows + roadmap M5 line; handoff next stage = M6).`;

phase("Discovery");
const discovery = await agent(
  `Read the Vetka repo at ${REPO} AFTER M4 landed (git log --oneline -6; git diff HEAD --stat; then map the M5 surface): src/domain/security.rs (existing SecurityDescriptor/ACE code from the clippy warnings), src/ui/properties/security.rs if present + the per-kind tab files M4 added, src/app/operations/access.rs if present, src/domain/effective_access.rs / the calculate_effective_access method site, src/app/ports.rs (M4 B's schema-editor additions — add M5 methods as NEW, do not reorder M4 code), src/domain/adminsd.rs if present, src/infra/demo/mod.rs seed (protected principals), src/ui/dialogs/delegation.rs if present. Return concise TEXT (not JSON): what already exists for each of the four M5 jobs (A ACL editor, B effective access, C delegation wizard, D AdminSDHolder/SDProp) and the exact edit points + which symbols are currently dead-code (e.g. calculate_effective_access) that B must make live. Do not edit anything.`,
  { label: "discovery", phase: "Discovery", model: MODEL },
);

log("m5 discovery: " + (typeof discovery === "string" ? discovery.slice(0, 500) : JSON.stringify(discovery).slice(0, 500)));

phase("Implement");
const implement = await parallel([
  () =>
    agent(
      `Vetka M5 - YOUR FILES: src/domain/security.rs + src/ui/properties/security.rs (NEW Owner/DACL/SACL tab) + src/app/operations/access.rs (NEW apply_owner/apply_dacl/apply_sacl) + tests. ${CONTRACT} Step 0: git log --oneline -3 && git diff HEAD --stat; preserve M4 (never revert). Task: data-drive the Owner/DACL/SACL tab from security.rs descriptors; inheritance enable/disable/convert/propagate; object vs attribute ACEs; property sets; validated writes; control access rights. Tests: apply_owner flips owner on demo entry; apply_dacl adds an ACE and propagate_inheritance flips the inherited flag; a control-access right is recognized. Do NOT touch domain/schema.rs (M4 B), operations/copy.rs (M4 C), app/verification.rs (M4 D), app/search, infra/ldap write impls. Return: cargo test -p vetka --lib app::operations::access + domain::security result lines.`,
      { label: "impl-acl-editor", phase: "Implement", model: MODEL },
    ),
  () =>
    agent(
      `Vetka M5 - YOUR FILES: src/domain/effective_access.rs (make the existing dead calculate_effective_access live) + src/ui/properties/effective_access.rs (NEW renderer) + a NEW method on src/app/ports.rs (do not modify M4 B's schema-editor code — append only). ${CONTRACT} Step 0: git status; preserve M4. Task: implement effective-access with equivalent semantics to ADUC Effective Access tab and explicitly shown limitations (what cannot be computed without a real DC). Wire calculate_effective_access so the dead-code warning clears. Tests: effective access for an owner = full; for a denied ACE = denied; a limitation is surfaced as a string for the lab-gated part. Do NOT touch ui/properties/security.rs (A owns), operations/access.rs (A owns), domain/adminsd.rs (D owns). Return: cargo test -p vetka --lib domain::effective_access result lines.`,
      { label: "impl-effective-access", phase: "Implement", model: MODEL },
    ),
  () =>
    agent(
      `Vetka M5 - YOUR FILES: src/ui/dialogs/delegation.rs (NEW wizard) + src/app/operations/delegate.rs (NEW: built-in templates + custom task) + src/domain/delegation.rs (NEW template descriptors) + tests. ${CONTRACT} Step 0: git status; preserve M4. Task: Delegation of Control wizard — built-in templates (e.g. 'Reset passwords', 'Create/delete users') + a custom task picker; emits delegate() port calls. Tests: built-in template creates the expected ACE set on a demo OU; custom task picks target object/attribute rights. Do NOT touch domain/security.rs (A owns), domain/effective_access.rs (B owns), domain/adminsd.rs (D owns). Return: cargo test -p vetka --lib app::operations::delegate result lines.`,
      { label: "impl-delegation-wizard", phase: "Implement", model: MODEL },
    ),
  () =>
    agent(
      `Vetka M5 - YOUR FILES: src/domain/adminsd.rs (NEW: protected-principal set + SDProp refusal) + src/app/operations/protect.rs (NEW: refuse-silent-AdminSDHolder-edit path) + tests. D must NOT edit A's ui/properties/security.rs — D surfaces refusal through a returned AppEffect that A's renderer reads (A owns that file). ${CONTRACT} Step 0: git status; preserve M4. Task: protected principals (Administrator/Domain Admins/Enterprise Admins) + AdminSDHolder/SDProp — a write to a protected principal's ACL is REFUSED and the refusal is surfaced to the UI (never a silent AdminSDHolder edit). Tests: applying a DACL to 'Administrator' returns a refusal AppEffect containing the principal name; applying to a non-protected demo user succeeds. Do NOT touch domain/security.rs, operations/access.rs (A owns), app/ports.rs (B owns the method append). Return: cargo test -p vetka --lib domain::adminsd result lines.`,
      { label: "impl-adminsd-protection", phase: "Implement", model: MODEL },
    ),
]);

phase("Integrate");
const integrate = await agent(
  `You are the Vetka M5 Integrate agent. ${CONTRACT} The four M5 implementers (ACL editor, effective access, delegation wizard, AdminSDHolder/SDProp) have finished editing in your shared worktree. Steps: (1) git status --short --untracked-files=all; if any file is owned by two implementers AND shows conflict markers (<<<<<<< / ======= / >>>>>>>), resolve by keeping M4 content intact and merging M5 additions; if unresolvable, report the file. (2) cargo fmt --all. (3) cargo test --workspace --locked --features ldap — paste the final 'test result:' lines for every binary and the FAIL count. (4) cargo check --workspace --locked --features ldap and count '^warning:' lines; confirm <=27 (the consolidated stage1-exit baseline) i.e. 0 new warnings; if a new dead-code warning appears on an M5-added symbol, wire its demo path or #[allow(dead_code)] with a comment. (5) git add -A && git commit (message: 'm5: ACL editor (Owner/DACL/SACL + inheritance), effective access, delegation wizard, AdminSDHolder/SDProp protection; N tests green, 0 new warnings vs 27'). (6) If tests fail or a new warning persists, fix the defect yourself in this same step (edit -> fmt -> cargo test -> cargo check) and re-commit; do not leave a red tree. Return one paragraph: conflicts found/resolved, final test result lines, warning count vs 27, commit hash.`,
  { label: "integrate", phase: "Integrate", model: MODEL },
);

phase("Review");
const review = await agent(
  `You are the Vetka M5 independent Review agent. You are NOT one of the implementers. ${CONTRACT} Verify on the landed tree (git show HEAD --stat + full diff of the M5 commit, cargo test --workspace --locked --features ldap, cargo fmt --all -- --check, cargo check warning count vs 27). Produce a defect report: for each defect give (a) file:line, (b) objective evidence (command output / diff line / test name), (c) severity (major/minor), (d) consequence, (e) exact fix. Check specifically: (1) M4 changes survived (field coverage, schema-driven editor, copy-user no-secrets, write→ADUC harness) — nothing reverted; (2) AdminSDHolder/SDProp refusal is surfaced to the UI (never silent) AND contains the principal name; (3) effective access shows limitations (lab-gated part surfaced as string); (4) delegation wizard built-in + custom both tested; (5) 0 new warnings vs 27; (6) fmt exit 0. Also note anything owed-but-missing. Return the report as TEXT (defect list + verdict: pass / pass-with-minor / fail). Do not edit files.`,
  { label: "review", phase: "Review", model: MODEL },
);

phase("Docs");
const docs = await agent(
  `You are the Vetka M5 Docs agent (docs only, no source). ${CONTRACT} After the M5 Integrate finale lands the commit and after the independent Review, update the docs against the captured M4 baseline: (1) docs/development/progress.md — M5 section header 'DONE' with the commit hash, demo-qualified vs lab-gated wording (ACL editor/effective-access/delegation demo-qualified; AdminSDHolder refusal demo-qualified; real DC effective-access still lab-gated → partial); keep M1-M4 rows as-is. (2) docs/product/feature-matrix.md — set M5 rows (ACL editor, effective access, delegation wizard, AdminSDHolder/SDProp) to done-demo / partial-lab-gated; keep M4 rows as M4 landed them. (3) docs/development/roadmap.md — M5 line status; M6 remains next stage. (4) docs/development/handoff.md — next stage = M6 (Domain/DC/RODC/FSMO). Return the three file paths + exact lines changed. Do not touch source.`,
  { label: "docs", phase: "Docs", model: MODEL },
);

return { phase: "done", discovery: discovery.slice(0, 300), implement: implement.map(r => typeof r === "string" ? r.slice(0, 80) : "ok"), integrate: typeof integrate === "string" ? integrate.slice(0, 500) : "ok", review: typeof review === "string" ? review.slice(0, 500) : "ok", docs: typeof docs === "string" ? docs.slice(0, 300) : "ok" };