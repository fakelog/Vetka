export const meta = {
  name: "vetka-m9",
  description:
    "M9: Pilot & replacement. Observation -> delegated ops in pilot OUs -> wider rollout; every RSAT fallback is logged with reason; >=10 working days in pilot; all approved daily tasks done in Vetka; zero open mandatory ADUC walkthroughs for the claimed profile; signed T24. Independent review + docs update. Every agent: GigaChat-4-708B-A41B.",
  whenToUse:
    "M9 milestone (final stage), run ONLY after vetka-m8 completes and its commit lands (M8 owns app/matrix.rs + app/load.rs + ui/accessibility.rs + i18n.rs + app/corporate_config.rs + packaging/* + app/clean_machine.rs + app/safety_invariants.rs). M9 must not start while M8 writers are live. Closes the final feature-matrix rows (pilot observation, delegated ops in pilot OUs, RSAT-fallback logging, >=10 working days, all-approved-daily-tasks-in-Vetka, zero-open-mandatory-ADUC-walkthroughs, signed T24) and the overall M3->M9 Definition of Done.",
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
AUTHORITATIVE CONTRACT (do NOT deviate). M9 assumes M8 landed (matrix/load/a11y/l10n/corporate-config + signed packaging/install-update-rollback/offline + clean-machine + 4 safety invariants, on M7 LAPS/BitLocker/EXT, on M6 domain/DC/RODC/FSMO, on M5 ACL/effective-access/delegation/AdminSDHolder, on M4, on M3 stage2 723e0b4 + consolidated fix 5ae6bb4). M9 must ADD, never revert earlier changes. Cargo gate after integrate: cargo test --workspace --locked --features ldap 0 failures AND cargo fmt --all -- --check exit 0 AND 0 NEW warnings vs the 27 baseline.

File ownership (hard, within M9 implementers; all earlier files committed by launch time):
- A Pilot observation + delegated ops in pilot OUs + wider rollout: src/app/pilot.rs (NEW: pilot observation recorder + delegated-ops executor scoped to pilot OUs + rollout emitter) + src/app/operations/pilot_ops.rs (NEW: delegated ops command set) + tests. Do NOT touch app/matrix.rs / app/load.rs (M8 A), packaging/* (M8 B), app/clean_machine.rs / app/safety_invariants.rs (M8 C).
- B RSAT-fallback logging + >=10 working days + signed T24: src/app/rsat_fallback.rs (NEW: every RSAT fallback logged with reason) + src/app/pilot_clock.rs (NEW: >=10 working-day pilot clock) + src/app/t24.rs (NEW: signed T24 record) + tests. Do NOT touch app/pilot.rs / operations/pilot_ops.rs (A owns).
- C All-approved-daily-tasks-in-Vetka + zero-open-mandatory-ADUC-walkthroughs: src/app/daily_tasks.rs (NEW: approved daily-task set + 'done in Vetka' tracker) + src/app/walkthroughs.rs (NEW: mandatory ADUC walkthrough registry + zero-open assertion for the claimed profile) + tests. Do NOT touch app/rsat_fallback.rs / app/pilot_clock.rs / app/t24.rs (B owns).
Integrate/Review/Docs: same roles as M8 (fmt + cargo test 0 failures, no NEW warnings vs 27; independent defect report; progress.md M9 DONE + feature-matrix M9 rows + roadmap M9 line + handoff 'M9 = final stage, product at DoD').`;

phase("Discovery");
const discovery = await agent(
  `Read the Vetka repo at ${REPO} AFTER M8 landed (git log --oneline -6; git diff HEAD --stat; map the M9 surface): src/app/pilot.rs / src/app/operations/pilot_ops.rs if present, src/app/rsat_fallback.rs / src/app/pilot_clock.rs / src/app/t24.rs if present, src/app/daily_tasks.rs / src/app/walkthroughs.rs if present, src/app/ports.rs (append M9 methods as NEW, do not reorder M4-M8 code). Return concise TEXT (not JSON): what already exists for each M9 job (A pilot observation+delegated ops+rollout, B RSAT-fallback logging+10-day clock+signed T24, C daily-tasks-in-Vetka+zero-open-walkthroughs) and the exact edit points. Do not edit anything.`,
  { label: "discovery", phase: "Discovery", model: MODEL },
);

log("m9 discovery: " + (typeof discovery === "string" ? discovery.slice(0, 500) : JSON.stringify(discovery).slice(0, 500)));

phase("Implement");
const implement = await parallel([
  () =>
    agent(
      `Vetka M9 - YOUR FILES: src/app/pilot.rs + src/app/operations/pilot_ops.rs + tests (all NEW). ${CONTRACT} Step 0: git log --oneline -3 && git diff HEAD --stat; preserve M8 (never revert). Task: pilot observation recorder; delegated-ops executor scoped to pilot OUs; wider-rollout emitter. Tests: observation records an entry with timestamp+actor+OU; a delegated op outside a pilot OU is refused (assert the refusal names the OU); rollout emitter only fires after the 10-working-day clock (stub the clock). Do NOT touch app/matrix.rs / app/load.rs / ui/accessibility.rs / i18n.rs / app/corporate_config.rs (M8 A), packaging/* (M8 B), app/clean_machine.rs / app/safety_invariants.rs (M8 C), app/rsat_fallback.rs / app/pilot_clock.rs / app/t24.rs (B owns), app/daily_tasks.rs / app/walkthroughs.rs (C owns). Return: cargo test -p vetka --lib app::pilot + app::operations::pilot_ops result lines.`,
      { label: "impl-pilot", phase: "Implement", model: MODEL },
    ),
  () =>
    agent(
      `Vetka M9 - YOUR FILES: src/app/rsat_fallback.rs + src/app/pilot_clock.rs + src/app/t24.rs + tests (all NEW). ${CONTRACT} Step 0: git status; preserve M8. Task: every RSAT fallback logged with reason (a fallback event writes a log record containing the reason); pilot clock >=10 working days (weekends excluded, clock stub allows test override); signed T24 record (demo-path signature marker, no real key). Tests: an RSAT fallback emits a log record whose message contains the reason string; a 9-working-day pilot is 'not yet' and a 10-working-day pilot is 'elapsed'; T24 record carries a signature marker. Do NOT touch app/pilot.rs / operations/pilot_ops.rs (A owns), app/daily_tasks.rs / app/walkthroughs.rs (C owns). Return: cargo test -p vetka --lib app::rsat_fallback + app::pilot_clock + app::t24 result lines.`,
      { label: "impl-rsat-t24", phase: "Implement", model: MODEL },
    ),
  () =>
    agent(
      `Vetka M9 - YOUR FILES: src/app/daily_tasks.rs + src/app/walkthroughs.rs + tests (all NEW). ${CONTRACT} Step 0: git status; preserve M8. Task: approved daily-task set with a 'done in Vetka' tracker (a task marked done-in-Vetka is recorded against the actor+date); mandatory ADUC walkthrough registry with a zero-open assertion for the claimed profile (assert returns open-count 0 for a fully-covered profile). Tests: marking a daily task done-in-Vetka records it (read-back equals actor+date); zero-open-walkthrough assertion passes for a fully-covered profile and fails (non-zero) for a profile with an open walkthrough. Do NOT touch app/pilot.rs / operations/pilot_ops.rs (A owns), app/rsat_fallback.rs / app/pilot_clock.rs / app/t24.rs (B owns). Return: cargo test -p vetka --lib app::daily_tasks + app::walkthroughs result lines.`,
      { label: "impl-daily-walkthroughs", phase: "Implement", model: MODEL },
    ),
]);

phase("Integrate");
const integrate = await agent(
  `You are the Vetka M9 Integrate agent. ${CONTRACT} The three M9 implementers (pilot observation+delegated ops+rollout, RSAT-fallback logging+10-day clock+signed T24, daily-tasks-in-Vetka+zero-open-walkthroughs) have finished editing in your shared worktree. Steps: (1) git status --short --untracked-files=all; resolve two-owner conflict markers keeping M8 content intact; if unresolvable report the file. (2) cargo fmt --all. (3) cargo test --workspace --locked --features ldap — paste final 'test result:' lines per binary + FAIL count. (4) cargo check --workspace --locked --features ldap, count '^warning:' lines, confirm <=27 (0 new warnings); wire demo path or #[allow(dead_code)] for any new dead-code warning on an M9 symbol. (5) git add -A && git commit ('m9: pilot observation + delegated ops in pilot OUs + wider rollout; RSAT-fallback logging with reason; 10-working-day pilot clock; signed T24; all-approved-daily-tasks-in-Vetka; zero-open-mandatory-ADUC-walkthroughs; N tests green, 0 new warnings vs 27'). (6) fix defects in this same step and re-commit; do not leave a red tree. Return one paragraph: conflicts, final test result lines, warning count vs 27, commit hash.`,
  { label: "integrate", phase: "Integrate", model: MODEL },
);

phase("Review");
const review = await agent(
  `You are the Vetka M9 independent Review agent (NOT an implementer). ${CONTRACT} Verify on the landed tree (git show HEAD --stat + full M9 diff, cargo test --workspace --locked --features ldap, cargo fmt --all -- --check, cargo check warning count vs 27). Defect report: (a) file:line, (b) objective evidence, (c) severity, (d) consequence, (e) exact fix. Check: (1) M8 changes survived (4 safety invariants each refusing+naming the violated invariant, install->update->rollback returns prior version, offline package no network call, a11y visible-focus flag) — nothing reverted; (2) delegated op outside a pilot OU is refused and names the OU; (3) RSAT fallback log record contains the reason; (4) 10-working-day clock: 9 = not-yet, 10 = elapsed; (5) T24 carries a signature marker; (6) zero-open-walkthrough assertion returns 0 for a fully-covered profile and non-zero otherwise; (7) 0 new warnings vs 27; (8) fmt exit 0. Note owed-but-missing. Return TEXT (defect list + verdict pass/pass-with-minor/fail). Do not edit files.`,
  { label: "review", phase: "Review", model: MODEL },
);

phase("Docs");
const docs = await agent(
  `You are the Vetka M9 Docs agent (docs only, no source). ${CONTRACT} After the M9 Integrate finale lands and after the independent Review, update docs vs the captured M8 baseline: (1) docs/development/progress.md — M9 header 'DONE' + commit hash, demo-qualified vs lab-gated wording (pilot observation/delegated-ops/RSAT-fallback-logging/10-day-clock/T24/daily-tasks-in-Vetka/zero-open-walkthroughs demo-qualified; real-DC pilot still lab-gated -> partial); keep M1-M8 rows as-is. (2) docs/product/feature-matrix.md — set M9 rows (pilot observation, delegated ops in pilot OUs, RSAT-fallback logging, >=10 working days, all-approved-daily-tasks-in-Vetka, zero-open-mandatory-ADUC-walkthroughs, signed T24) done-demo/partial; keep M8 rows as landed. (3) docs/development/roadmap.md — M9 line status (final stage); the M3->M9 chain is complete. (4) docs/development/handoff.md — 'M9 = final stage; product at Definition of Done'. Return the three file paths + exact lines changed. Do not touch source.`,
  { label: "docs", phase: "Docs", model: MODEL },
);

return { phase: "done", discovery: discovery.slice(0, 300), implement: implement.map(r => typeof r === "string" ? r.slice(0, 80) : "ok"), integrate: typeof integrate === "string" ? integrate.slice(0, 500) : "ok", review: typeof review === "string" ? review.slice(0, 500) : "ok", docs: typeof docs === "string" ? docs.slice(0, 300) : "ok" };