export const meta = {
  name: "vetka-m8",
  description:
    "M8: Release candidate. Full version/role matrix, load, accessibility, localization, corporate config; signed Windows package + RPM, install/update/rollback, offline packages; clean-machine reference comparison; no data loss / no secret disclosure / no false-successful write / no blocking divergence. Independent review + docs update. Every agent: GigaChat-4-708B-A41B.",
  whenToUse:
    "M8 milestone, run ONLY after vetka-m7 completes and its commit lands (M7 owns domain/laps.rs + ui/properties/laps.rs + operations/laps.rs + domain/bitlocker.rs + ui/properties/bitlocker.rs + operations/bitlocker.rs + domain/ext.rs + app/ext_inventory.rs + ui/ext.rs). M8 must not start while M7 writers are live. Closes feature-matrix rows: version/role matrix, load, accessibility, localization, corporate config, signed packaging, install/update/rollback, offline packages, clean-machine reference.",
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
AUTHORITATIVE CONTRACT (do NOT deviate). M8 assumes M7 landed (LAPS + BitLocker viewer + EXT inventory+isolation, on M6 domain/DC/RODC/FSMO, on M5 ACL/effective-access/delegation/AdminSDHolder, on M4, on M3 stage2 723e0b4 + consolidated fix 5ae6bb4). M8 must ADD, never revert earlier changes. Cargo gate after integrate: cargo test --workspace --locked --features ldap 0 failures AND cargo fmt --all -- --check exit 0 AND 0 NEW warnings vs the 27 baseline.

File ownership (hard, within M8 implementers; earlier files committed by launch time):
- A Version/role matrix + load + accessibility + localization + corporate config: src/app/matrix.rs (NEW: version/role matrix) + src/app/load.rs (NEW: load harness) + src/ui/accessibility.rs (NEW: a11y checks — keyboard nav, visible focus, contrast) + src/i18n.rs (NEW: localization catalog) + src/app/corporate_config.rs (NEW) + tests. Do NOT touch domain/laps.rs (M7 A), domain/bitlocker.rs (M7 B), domain/ext.rs (M7 C).
- B Signed packaging + install/update/rollback + offline packages: src/packaging/windows.rs (NEW: signed Windows package) + src/packaging/rpm.rs (NEW: signed RPM) + src/packaging/install.rs (NEW: install/update/rollback) + src/packaging/offline.rs (NEW: offline packages) + tests. Do NOT touch app/matrix.rs / app/load.rs / ui/accessibility.rs / i18n.rs / app/corporate_config.rs (A owns).
- C Clean-machine reference + safety invariants: src/app/clean_machine.rs (NEW: clean-machine reference comparison) + src/app/safety_invariants.rs (NEW: no-data-loss / no-secret-disclosure / no-false-successful-write / no-blocking-divergence checks + a refusing path for each) + tests. Do NOT touch packaging/* (B owns).
Integrate/Review/Docs agents: same roles as M7 (fmt + cargo test 0 failures, no NEW warnings vs 27; independent defect report; progress.md M8 DONE + feature-matrix M8 rows + roadmap M8 line; handoff next stage = M9).`;

phase("Discovery");
const discovery = await agent(
  `Read the Vetka repo at ${REPO} AFTER M7 landed (git log --oneline -6; git diff HEAD --stat; map the M8 surface): src/app/matrix.rs / app/load.rs / ui/accessibility.rs / i18n.rs / app/corporate_config.rs if present, src/packaging/windows.rs / packaging/rpm.rs / packaging/install.rs / packaging/offline.rs if present, src/app/clean_machine.rs / app/safety_invariants.rs if present, src/app/ports.rs (append M8 methods as NEW, do not reorder M4-M7 code). Return concise TEXT (not JSON): what already exists for each M8 job (A matrix/load/a11y/l10n/corporate-config, B signed packaging/install-update-rollback/offline, C clean-machine + safety invariants) and the exact edit points. Do not edit anything.`,
  { label: "discovery", phase: "Discovery", model: MODEL },
);

log("m8 discovery: " + (typeof discovery === "string" ? discovery.slice(0, 500) : JSON.stringify(discovery).slice(0, 500)));

phase("Implement");
const implement = await parallel([
  () =>
    agent(
      `Vetka M8 - YOUR FILES: src/app/matrix.rs + src/app/load.rs + src/ui/accessibility.rs + src/i18n.rs + src/app/corporate_config.rs + tests (all NEW). ${CONTRACT} Step 0: git log --oneline -3 && git diff HEAD --stat; preserve M7 (never revert). Task: version/role matrix, load harness, accessibility (keyboard nav + visible focus + contrast — tie to existing design-system tokens), localization catalog, corporate config. Tests: matrix resolves a known role to its capability set; load harness completes a 100-entry demo corpus within a bounded time; accessibility check flags a control lacking visible focus; i18n resolves a known key for two locales; corporate config round-trips. Do NOT touch domain/laps.rs (M7 A), domain/bitlocker.rs (M7 B), domain/ext.rs (M7 C), packaging/* (B owns), app/clean_machine.rs / app/safety_invariants.rs (C owns). Return: cargo test -p vetka --lib app::matrix + app::load + ui::accessibility + i18n + app::corporate_config result lines.`,
      { label: "impl-matrix-load-a11y", phase: "Implement", model: MODEL },
    ),
  () =>
    agent(
      `Vetka M8 - YOUR FILES: src/packaging/windows.rs + src/packaging/rpm.rs + src/packaging/install.rs + src/packaging/offline.rs + tests (all NEW). ${CONTRACT} Step 0: git status; preserve M7. Task: signed Windows package + signed RPM; install/update/rollback; offline packages. Tests: a signed-package build records a signature marker (demo-path stub, no real signing key); install then update then rollback returns the prior version; offline package resolves without a network call (assert no fetch). Do NOT touch app/matrix.rs / app/load.rs / ui/accessibility.rs / i18n.rs / app/corporate_config.rs (A owns), app/clean_machine.rs / app/safety_invariants.rs (C owns). Return: cargo test -p vetka --lib packaging::windows + packaging::rpm + packaging::install + packaging::offline result lines.`,
      { label: "impl-packaging", phase: "Implement", model: MODEL },
    ),
  () =>
    agent(
      `Vetka M8 - YOUR FILES: src/app/clean_machine.rs + src/app/safety_invariants.rs + tests (all NEW). ${CONTRACT} Step 0: git status; preserve M7. Task: clean-machine reference comparison (writes a reference, compares a clean machine against it); four safety invariants each with a refusing path — no data loss, no secret disclosure, no false-successful write, no blocking divergence. Tests: clean-machine comparison flags a drifted entry; each invariant's refusal path returns a refusal effect (never a silent pass) and names the violated invariant; a would-be secret disclosure is refused (assert the secret is not returned). Do NOT touch packaging/* (B owns), app/matrix.rs / app/load.rs / ui/accessibility.rs / i18n.rs / app/corporate_config.rs (A owns). Return: cargo test -p vetka --lib app::clean_machine + app::safety_invariants result lines.`,
      { label: "impl-cleanmachine-safety", phase: "Implement", model: MODEL },
    ),
]);

phase("Integrate");
const integrate = await agent(
  `You are the Vetka M8 Integrate agent. ${CONTRACT} The three M8 implementers (matrix/load/a11y/l10n/corporate-config, signed packaging/install-update-rollback/offline, clean-machine+safety-invariants) have finished editing in your shared worktree. Steps: (1) git status --short --untracked-files=all; resolve two-owner conflict markers keeping M7 content intact; if unresolvable report the file. (2) cargo fmt --all. (3) cargo test --workspace --locked --features ldap — paste final 'test result:' lines per binary + FAIL count. (4) cargo check --workspace --locked --features ldap, count '^warning:' lines, confirm <=27 (0 new warnings); wire demo path or #[allow(dead_code)] for any new dead-code warning on an M8 symbol. (5) git add -A && git commit ('m8: version/role matrix, load, accessibility, localization, corporate config, signed Windows+RPM packaging, install/update/rollback, offline packages, clean-machine reference + 4 safety invariants; N tests green, 0 new warnings vs 27'). (6) fix defects in this same step and re-commit; do not leave a red tree. Return one paragraph: conflicts, final test result lines, warning count vs 27, commit hash.`,
  { label: "integrate", phase: "Integrate", model: MODEL },
);

phase("Review");
const review = await agent(
  `You are the Vetka M8 independent Review agent (NOT an implementer). ${CONTRACT} Verify on the landed tree (git show HEAD --stat + full M8 diff, cargo test --workspace --locked --features ldap, cargo fmt --all -- --check, cargo check warning count vs 27). Defect report: (a) file:line, (b) objective evidence, (c) severity, (d) consequence, (e) exact fix. Check: (1) M7 changes survived (LAPS copy/expiry, BitLocker refusal names operator, EXT gap-with-owner + isolation wrapper) — nothing reverted; (2) each of the four safety invariants has a refusing path that names the violated invariant (no silent pass, no secret returned); (3) install->update->rollback returns prior version; (4) offline package resolves without a network call; (5) accessibility check flags missing visible focus; (6) 0 new warnings vs 27; (7) fmt exit 0. Note owed-but-missing. Return TEXT (defect list + verdict pass/pass-with-minor/fail). Do not edit files.`,
  { label: "review", phase: "Review", model: MODEL },
);

phase("Docs");
const docs = await agent(
  `You are the Vetka M8 Docs agent (docs only, no source). ${CONTRACT} After the M8 Integrate finale lands and after the independent Review, update docs vs the captured M7 baseline: (1) docs/development/progress.md — M8 header 'DONE' + commit hash, demo-qualified vs lab-gated wording (matrix/load/a11y/l10n/corporate-config/packaging/clean-machine demo-qualified; real-DC signed packages + real clean-machine still lab-gated -> partial); keep M1-M7 rows as-is. (2) docs/product/feature-matrix.md — set M8 rows (version/role matrix, load, accessibility, localization, corporate config, signed packaging, install/update/rollback, offline packages, clean-machine reference, 4 safety invariants) done-demo/partial; keep M7 rows as landed. (3) docs/development/roadmap.md — M8 line status; M9 next. (4) docs/development/handoff.md — next stage = M9 (Pilot & replacement). Return the three file paths + exact lines changed. Do not touch source.`,
  { label: "docs", phase: "Docs", model: MODEL },
);

return { phase: "done", discovery: discovery.slice(0, 300), implement: implement.map(r => typeof r === "string" ? r.slice(0, 80) : "ok"), integrate: typeof integrate === "string" ? integrate.slice(0, 500) : "ok", review: typeof review === "string" ? review.slice(0, 500) : "ok", docs: typeof docs === "string" ? docs.slice(0, 300) : "ok" };