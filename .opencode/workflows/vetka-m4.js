export const meta = {
  name: "vetka-m4",
  description:
    "M4: remaining objects + schema-driven attribute editor. Full field coverage for user/group/computer/OU/contact/inetOrgPerson/published resources and the specialized tabs (Dial-in, RDS, Environment, Sessions, Remote Control, COM+, Password Replication, UNIX Attributes); schema-driven attribute editor (all syntaxes, only-set/required-optional/read-only filters, member/memberOf/reverse-ref semantics); copy-user template (new independent principal, new SID/GUID, no secrets copied); two-way write-in-Vetka→open-in-ADUC verification harness (demo-path stub + VETKA_LDAP_URL-gated isolated-lab test). Independent review + docs update. Every agent: GigaChat-4-708B-A41B.",
  whenToUse:
    "M4 milestone, run after vetka-m3-stage2 completes and its commit lands (723e0b4) plus the consolidated stage1-exit fix (5ae6bb4). Closes feature-matrix rows: remaining-objects field coverage, schema-driven attribute editor, copy-user template, write→ADUC two-way verification. M3 is verified complete (121 tests green, 0 new warnings vs 92/27).",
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
AUTHORITATIVE CONTRACT (do NOT deviate). M4 assumes M3 stage1+stage2 landed: commit 723e0b4 (filter editor RFC4515 escape+validate-no-silent-clear, GC catalog row + search read-through, LdapDirectory real write impls compile+fake-transport shape tests, group/enable/rename/move UI e2e on demo) on top of d55ceeb + 5ae6bb4 (consolidated stage1 exit: 0 new warnings vs 92/27, dead-code demo-path wired, bulk-delete confirm names target, query.rs round-trip wired). M4 must ADD, never revert M3 changes. Cargo gate after integrate: cargo test --workspace --locked --features ldap 0 failures AND cargo fmt --all -- --check exit 0 AND 0 NEW warnings vs the 92/27 baseline (currently exactly 27).

File ownership (hard):
- A full field coverage + specialized tabs: src/ui/properties/*.rs (the property tabs for user/group/computer/OU/contact/inetOrgPerson/published-resource) + src/app/operations/objects.rs (the write commands) + src/domain/schema.rs / object-kind enum (the field descriptors). ADD specialized-tab state (Dial-in, RDS, Environment, Sessions, Remote Control, COM+, Password Replication, UNIX Attributes) as data-driven rows keyed by ObjectKind; reuse the existing attribute editor widget. Do NOT touch src/infra/ldap (C owns), src/app/search (M3 A owns), src/app/catalog (M3 B owns), demo seed write paths (M3 C/D).
- B schema-driven attribute editor: src/domain/schema.rs (syntax descriptors: String/Int/Boolean/Enum/MultiValued/DN/SecurityDescriptor/Bitmask) + src/ui/properties/editor.rs (the renderer) + src/app/ports.rs (attribute read/write port). Implement 'only set' / 'required' / 'optional' / 'read-only' filters and member/memberOf/reverse-ref semantics. Do NOT touch ui/properties/* tab files (A owns them), infra/ldap (C owns), operations/objects.rs write commands (A owns).
- C copy-user template: src/app/operations/copy.rs (new file) + src/infra/demo/mod.rs (demo impl) + src/domain/object.rs (new-principal id/SID/GUID allocation, no-secrets-copied invariant) + src/ui/dialogs/copy.rs (dialog) + tests. New principal must get a fresh ObjectId + a fresh SID/GUID; must NOT copy userPassword/supplementalCredentials. Do NOT touch schema.rs (B owns), ldap write impls (C infra/ldap owns).
- D two-way write→ADUC verification harness: src/app/verification.rs (new file) + a cfg(test) demo-path stub asserting write-in-Vetka then read-back yields the same value + a VETKA_LDAP_URL-gated isolated-lab test that skips (not fails) without a DC. Do NOT touch ui files, operations write commands (A owns), schema (B owns).
Integrate/Review/Docs agents: same roles as M3 stage2 (fmt + cargo test --workspace --locked --features ldap 0 failures, no NEW warnings; independent defect report; progress.md + feature-matrix.md row updates: remaining-objects field coverage done-demo, schema-driven attribute editor done-demo, copy-user template done-demo, write→ADUC two-way = demo-qualified/lab-gated partial; honest lab-gating wording).`;

phase("Discovery");
const discovery = await agent(
  `Read the Vetka repo at ${REPO} AFTER M3 stage2 landed (git log --oneline -6; git diff HEAD --stat; then map the M4 target surface): src/ui/properties/ (which tab files exist per ObjectKind), src/domain/schema.rs (existing syntax/field descriptors), src/app/operations/objects.rs (write commands), src/infra/demo/mod.rs (seed entries per kind), src/app/ports.rs (attribute read/write port), src/ui/dialogs/copy.rs if present, src/app/operations/copy.rs if present. Return concise TEXT (not JSON): what already exists for each of the four M4 jobs (A field coverage/tabs, B schema editor, C copy-user template, D write→ADUC harness) and the exact edit points + which ObjectKinds lack full field coverage. Do not edit anything.`,
  { label: "discovery", phase: "Discovery", model: MODEL },
);

log("m4 discovery: " + (typeof discovery === "string" ? discovery.slice(0, 500) : JSON.stringify(discovery).slice(0, 500)));

phase("Implement");
const implement = await parallel([
  () =>
    agent(
      `Vetka M4 - YOUR FILES: src/ui/properties/*.rs (per-kind tab files) + src/app/operations/objects.rs (write commands) + src/domain/object-kind enum (field descriptors). ${CONTRACT} Step 0: git log --oneline -3 && git diff HEAD --stat; preserve M3 changes (never revert). Task: data-drive the specialized tabs (Dial-in, RDS, Environment, Sessions, Remote Control, COM+, Password Replication, UNIX Attributes) keyed by ObjectKind so user/group/computer/OU/contact/inetOrgPerson/published-resource render full field coverage; reuse the existing attribute editor widget; add tests in src/ui/properties/tests.rs or src/app/operations/tests.rs asserting a demo entry of each kind round-trips its fields through the editor (write→read-back). Do NOT touch src/infra/ldap, src/app/search, src/app/catalog, infra/demo write seed. Return: files changed + cargo test -p vetka --lib app::properties + app::operations result lines.`,
      { label: "impl-field-coverage", phase: "Implement", model: MODEL },
    ),
  () =>
    agent(
      `Vetka M4 - YOUR FILES: src/domain/schema.rs (syntax descriptors) + src/ui/properties/editor.rs (renderer) + src/app/ports.rs (attribute read/write port). ${CONTRACT} Step 0: git status; preserve M3 changes. Task: implement the schema-driven attribute editor — syntax descriptors String/Int/Boolean/Enum/MultiValued/DN/SecurityDescriptor/Bitmask; the renderer filters by 'only set' / 'required' / 'optional' / 'read-only'; member/memberOf/reverse-ref semantics (memberOf computed from reverse refs, not stored). Tests: schema round-trip (descriptor→render→parse) for each syntax; filter enum test; memberOf reverse-ref test on a demo group. Do NOT touch ui/properties per-kind tab files (A owns), infra/ldap (C owns), operations/objects.rs write commands (A owns). Return: cargo test -p vetka --lib domain::schema + app::ports result lines.`,
      { label: "impl-schema-editor", phase: "Implement", model: MODEL },
    ),
  () =>
    agent(
      `Vetka M4 - YOUR FILES: src/app/operations/copy.rs (NEW) + src/infra/demo/mod.rs (demo impl) + src/domain/object.rs (new-principal id/SID/GUID allocation) + src/ui/dialogs/copy.rs (dialog) + tests. ${CONTRACT} Step 0: git status; preserve M3. Task: copy-user template — creates a NEW independent principal with a fresh ObjectId and a fresh SID/GUID; must NOT copy userPassword/supplementalCredentials (assert the copy has no password). Demo impl in infra/demo/mod.rs. Tests: copy yields distinct id/sid/guid; copy has empty password; copy preserves non-secret fields. Do NOT touch schema.rs (B owns), infra/ldap write impls (C infra/ldap owns), ui/properties tabs (A owns). Return: cargo test -p vetka --lib app::operations::copy result lines.`,
      { label: "impl-copy-user-template", phase: "Implement", model: MODEL },
    ),
  () =>
    agent(
      `Vetka M4 - YOUR FILES: src/app/verification.rs (NEW) + cfg(test) demo-path stub + VETKA_LDAP_URL-gated isolated-lab test. ${CONTRACT} Step 0: git status; preserve M3. Task: two-way write-in-Vetka→open-in-ADUC verification harness — a cfg(test) demo-path stub that writes an attribute via the demo provider then reads it back asserting equality; a VETKA_LDAP_URL-gated isolated-lab test that skips (not fails) without a DC. Do NOT touch ui files, operations write commands (A owns), schema (B owns), copy.rs (C owns). Return: cargo test -p vetka --lib app::verification result lines.`,
      { label: "impl-verification-harness", phase: "Implement", model: MODEL },
    ),
]);

phase("Integrate");
const integrate = await agent(
  `You are the Vetka M4 Integrate agent. ${CONTRACT} The four M4 implementers (field-coverage, schema-editor, copy-user-template, verification-harness) have finished editing in your shared worktree. Steps: (1) git status --short --untracked-files=all; if any file is owned by two implementers AND shows conflict markers (<<<<<<< / ======= / >>>>>>>), resolve by keeping the M3 stage2 content intact and merging M4 additions; if unresolvable, report the file. (2) cargo fmt --all. (3) cargo test --workspace --locked --features ldap — paste the final 'test result:' lines for every binary and the FAIL count. (4) cargo check --workspace --locked --features ldap and count '^warning:' lines; confirm the count is <=27 (the 92/27 baseline) i.e. 0 new warnings; if a new dead-code warning appears on an M4-added symbol, wire its demo path or #[allow(dead_code)] with a comment. (5) git add -A && git commit (message: 'm4: field coverage + schema-driven attribute editor + copy-user template + write->ADUC verification harness; N tests green, 0 new warnings vs 92/27'). (6) If tests fail or a new warning persists, fix the defect yourself in this same step (edit -> fmt -> cargo test -> cargo check) and re-commit; do not leave a red tree. Return one paragraph: conflicts found/resolved, the final test result lines, the warning count vs 27, and the commit hash.`,
  { label: "integrate", phase: "Integrate", model: MODEL },
);

phase("Review");
const review = await agent(
  `You are the Vetka M4 independent Review agent. You are NOT one of the implementers. ${CONTRACT} Verify on the landed tree (git show HEAD --stat + the full diff of the M4 commit, cargo test --workspace --locked --features ldap, cargo fmt --all -- --check, cargo check warning count vs 27). Produce a defect report: for each defect give (a) file:line, (b) the objective evidence (command output / diff line / test name), (c) severity (major/minor), (d) consequence, (e) the exact fix. Check specifically: (1) did M3 stage2 changes survive (filter editor RFC4515 escape + validate-no-silent-clear, GC catalog row, LdapDirectory write impls, group/enable/rename/move e2e, consolidated stage1-exit 0-new-warnings wiring) — nothing reverted; (2) copy-user template must NOT copy secrets (assert in tests); (3) write→ADUC harness is lab-gated skip-not-fail; (4) 0 new warnings vs 27 baseline; (5) fmt exit 0. Also note anything owed-but-missing (e.g. a specialized tab with no test). Return the report as TEXT (defect list + verdict: pass / pass-with-minor / fail). Do not edit files.`,
  { label: "review", phase: "Review", model: MODEL },
);

phase("Docs");
const docs = await agent(
  `You are the Vetka M4 Docs agent (docs only, no source). ${CONTRACT} After the M4 Integrate finale lands the commit and after the independent Review, update the docs against the captured M3 baseline: (1) docs/development/progress.md — M4 section header 'DONE' with the commit hash, the demo-qualified vs lab-gated wording (copy-user/secrets assertion demo-qualified; write→ADUC two-way = partial until lab DC); keep M1/M2/M3 rows as-is. (2) docs/product/feature-matrix.md — set the M4 rows (remaining-objects field coverage, schema-driven attribute editor, copy-user template) to done-demo and write→ADUC two-way to partial/lab-gated; keep L32/L33/L44/L31/L38 as M3 landed them. (3) docs/development/roadmap.md — M4 line status; M5 remains the next stage. (4) docs/development/handoff.md — next stage = M5 (ACL/delegation/effective permissions). Return: the three file paths + the exact lines changed. Do not touch source.`,
  { label: "docs", phase: "Docs", model: MODEL },
);

return { phase: "done", discovery: discovery.slice(0, 300), implement: implement.map(r => typeof r === "string" ? r.slice(0, 80) : "ok"), integrate: typeof integrate === "string" ? integrate.slice(0, 500) : "ok", review: typeof review === "string" ? review.slice(0, 500) : "ok", docs: typeof docs === "string" ? docs.slice(0, 300) : "ok" };