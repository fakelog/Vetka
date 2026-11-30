export const meta = {
  name: "vetka-m7",
  description:
    "M7: extensions & platforms. LAPS tab (read/copy/expiry/expire-now; encrypted variant rights); BitLocker Recovery Password Viewer (multi-key, first-8-chars search, forest, delegated-operator refusal); EXT inventory (displaySpecifiers, taskpads, Exchange pages, corporate commands) — each mandatory extension has a real tested scenario or an explicit gap with owner; component failure does not break the window. Independent review + docs update. Every agent: GigaChat-4-708B-A41B.",
  whenToUse:
    "M7 milestone, run ONLY after vetka-m6 completes and its commit lands (M6 owns domain/domain.rs + ui/properties/domain.rs + operations/fsmo.rs + domain/rodc.rs + ui/properties/rodc.rs + operations/rodc.rs + operations/metadata_cleanup.rs + operations/cross_domain_move.rs + domain/move.rs; M7 must not start while M6 writers are live). Closes feature-matrix rows: LAPS, BitLocker viewer, EXT inventory, component-failure isolation.",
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
AUTHORITATIVE CONTRACT (do NOT deviate). M7 assumes M6 landed (domain/DFL/FFL+FSMO transfer, RODC+PRP+decommission, metadata cleanup + cross-domain move, on top of M5 ACL/effective-access/delegation/AdminSDHolder, on M4 field-coverage/schema-editor/copy-user/verification, on M3 stage2 723e0b4 + consolidated fix 5ae6bb4). M7 must ADD, never revert earlier changes. Cargo gate after integrate: cargo test --workspace --locked --features ldap 0 failures AND cargo fmt --all -- --check exit 0 AND 0 NEW warnings vs the 27 baseline.

File ownership (hard, within M7 implementers; earlier-stage files are committed by launch time):
- A LAPS tab: src/domain/laps.rs (NEW: LAPS password descriptor + expiry/expire-now + encrypted-variant rights) + src/ui/properties/laps.rs (NEW renderer: read/copy/expiry/expire-now) + src/app/operations/laps.rs (NEW: read + copy + expire-now commands; copy-to-clipboard path) + tests. Do NOT touch domain/rodc.rs (M6 B), operations/fsmo.rs (M6 A), ui/properties/domain.rs (M6 A).
- B BitLocker viewer: src/domain/bitlocker.rs (NEW: recovery-password descriptor, multi-key, first-8-chars search) + src/ui/properties/bitlocker.rs (NEW renderer) + src/app/operations/bitlocker.rs (NEW: forest-wide read + delegated-operator refusal path) + tests. Do NOT touch domain/laps.rs (A owns).
- C EXT inventory + failure isolation: src/domain/ext.rs (NEW: displaySpecifiers/taskpads/Exchange-pages/corporate-commands descriptors; each mandatory extension = real tested scenario OR explicit gap-with-owner) + src/app/ext_inventory.rs (NEW inventory runner) + src/ui/ext.rs (NEW: component-failure-isolation wrapper so a failing extension does not break the window) + tests. Do NOT touch domain/bitlocker.rs (B owns), ui/properties/laps.rs (A owns).
Integrate/Review/Docs agents: same roles as M6 (fmt + cargo test 0 failures, no NEW warnings vs 27; independent defect report; progress.md M7 DONE + feature-matrix LAPS/BitLocker/EXT rows + roadmap M7 line; handoff next stage = M8).`;

phase("Discovery");
const discovery = await agent(
  `Read the Vetka repo at ${REPO} AFTER M6 landed (git log --oneline -6; git diff HEAD --stat; map the M7 surface): src/domain/laps.rs / src/ui/properties/laps.rs / src/app/operations/laps.rs if present, src/domain/bitlocker.rs / ui/properties/bitlocker.rs / operations/bitlocker.rs if present, src/domain/ext.rs / app/ext_inventory.rs / ui/ext.rs if present, src/app/ports.rs (M4/M5/M6 additions — append M7 methods as NEW, do not reorder). Return concise TEXT (not JSON): what already exists for each M7 job (A LAPS, B BitLocker, C EXT inventory + failure isolation) and the exact edit points. Do not edit anything.`,
  { label: "discovery", phase: "Discovery", model: MODEL },
);

log("m7 discovery: " + (typeof discovery === "string" ? discovery.slice(0, 500) : JSON.stringify(discovery).slice(0, 500)));

phase("Implement");
const implement = await parallel([
  () =>
    agent(
      `Vetka M7 - YOUR FILES: src/domain/laps.rs + src/ui/properties/laps.rs + src/app/operations/laps.rs + tests (all NEW). ${CONTRACT} Step 0: git log --oneline -3 && git diff HEAD --stat; preserve M6 (never revert). Task: LAPS tab — read/copy/expiry/expire-now; encrypted-variant rights. Tests: laps read returns a value on a demo LAPS-enabled computer; copy-to-clipboard path emits the copy effect; expire-now flips the expiry flag. Do NOT touch domain/rodc.rs (M6 B), operations/fsmo.rs (M6 A), ui/properties/domain.rs (M6 A), domain/bitlocker.rs (B owns), domain/ext.rs (C owns). Return: cargo test -p vetka --lib domain::laps + app::operations::laps result lines.`,
      { label: "impl-laps", phase: "Implement", model: MODEL },
    ),
  () =>
    agent(
      `Vetka M7 - YOUR FILES: src/domain/bitlocker.rs + src/ui/properties/bitlocker.rs + src/app/operations/bitlocker.rs + tests (all NEW). ${CONTRACT} Step 0: git status; preserve M6. Task: BitLocker Recovery Password Viewer — multi-key, first-8-chars search, forest-wide read, delegated-operator refusal path. Tests: multi-key returns >1 recovery password on a demo volume; first-8-chars search matches; delegated-operator refusal returns a refusal effect naming the operator. Do NOT touch domain/laps.rs (A owns), domain/ext.rs (C owns). Return: cargo test -p vetka --lib domain::bitlocker + app::operations::bitlocker result lines.`,
      { label: "impl-bitlocker", phase: "Implement", model: MODEL },
    ),
  () =>
    agent(
      `Vetka M7 - YOUR FILES: src/domain/ext.rs + src/app/ext_inventory.rs + src/ui/ext.rs + tests (all NEW). ${CONTRACT} Step 0: git status; preserve M6. Task: EXT inventory — displaySpecifiers, taskpads, Exchange pages, corporate commands; each mandatory extension has a real tested scenario OR an explicit gap-with-owner record; component-failure-isolation wrapper so one failing extension does not break the window. Tests: inventory enumerates 4 extension kinds; a failing extension is captured as a gap-with-owner and does not abort the window (assert the wrapper returns the other components' results). Do NOT touch domain/laps.rs (A owns), domain/bitlocker.rs (B owns). Return: cargo test -p vetka --lib domain::ext + app::ext_inventory + ui::ext result lines.`,
      { label: "impl-ext-inventory", phase: "Implement", model: MODEL },
    ),
]);

phase("Integrate");
const integrate = await agent(
  `You are the Vetka M7 Integrate agent. ${CONTRACT} The three M7 implementers (LAPS, BitLocker, EXT inventory+isolation) have finished editing in your shared worktree. Steps: (1) git status --short --untracked-files=all; resolve any two-owner conflict markers keeping M6 content intact; if unresolvable report the file. (2) cargo fmt --all. (3) cargo test --workspace --locked --features ldap — paste final 'test result:' lines per binary + FAIL count. (4) cargo check --workspace --locked --features ldap, count '^warning:' lines, confirm <=27 (0 new warnings); wire demo path or #[allow(dead_code)] for any new dead-code warning on an M7 symbol. (5) git add -A && git commit ('m7: LAPS tab, BitLocker recovery-password viewer, EXT inventory + component-failure isolation; N tests green, 0 new warnings vs 27'). (6) fix defects in this same step and re-commit; do not leave a red tree. Return one paragraph: conflicts, final test result lines, warning count vs 27, commit hash.`,
  { label: "integrate", phase: "Integrate", model: MODEL },
);

phase("Review");
const review = await agent(
  `You are the Vetka M7 independent Review agent (NOT an implementer). ${CONTRACT} Verify on the landed tree (git show HEAD --stat + full M7 diff, cargo test --workspace --locked --features ldap, cargo fmt --all -- --check, cargo check warning count vs 27). Defect report: (a) file:line, (b) objective evidence, (c) severity, (d) consequence, (e) exact fix. Check: (1) M6 changes survived (domain/DFL/FFL+FSMO transfer confirm names role, RODC+PRP, metadata-cleanup platform mechanism, cross-domain move RID-Master both domains) — nothing reverted; (2) LAPS copy-to-clipboard path exists and expire-now flips expiry; (3) BitLocker delegated-operator refusal names the operator; (4) EXT inventory marks each mandatory extension tested-or-gap-with-owner and the isolation wrapper does not abort the window on one failure; (5) 0 new warnings vs 27; (6) fmt exit 0. Note owed-but-missing. Return TEXT (defect list + verdict pass/pass-with-minor/fail). Do not edit files.`,
  { label: "review", phase: "Review", model: MODEL },
);

phase("Docs");
const docs = await agent(
  `You are the Vetka M7 Docs agent (docs only, no source). ${CONTRACT} After the M7 Integrate finale lands and after the independent Review, update docs vs the captured M6 baseline: (1) docs/development/progress.md — M7 header 'DONE' + commit hash, demo-qualified vs lab-gated wording (LAPS/BitLocker/EXT demo-qualified; real-DC LAPS/BitLocker still lab-gated -> partial); keep M1-M6 rows as-is. (2) docs/product/feature-matrix.md — set M7 rows (LAPS, BitLocker viewer, EXT inventory, component-failure isolation) done-demo/partial; keep M6 rows as landed. (3) docs/development/roadmap.md — M7 line status; M8 next. (4) docs/development/handoff.md — next stage = M8 (Release candidate). Return the three file paths + exact lines changed. Do not touch source.`,
  { label: "docs", phase: "Docs", model: MODEL },
);

return { phase: "done", discovery: discovery.slice(0, 300), implement: implement.map(r => typeof r === "string" ? r.slice(0, 80) : "ok"), integrate: typeof integrate === "string" ? integrate.slice(0, 500) : "ok", review: typeof review === "string" ? review.slice(0, 500) : "ok", docs: typeof docs === "string" ? docs.slice(0, 300) : "ok" };