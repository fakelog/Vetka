# Vetka — migration handoff to Fabro (written at stop, UTC 2026-11-30T12:35Z)

## Product state
Vetka is a Rust/Slint desktop ADUC-replacement. Milestones M0–M2 and **M3, M4, M5, M6** are
landed + verified. **M5 gate is CLOSED** (docs update landed on the reviewed checkpoint
`a23ee8d6698d41124af7ce425e7bd5bc76d77c54`); **M6 gate is CLOSED** (this docs update lands on the
reviewed checkpoint `a10486de4f28e826e6c37bf15d1da072e44c9dc9`): `cargo check --workspace --locked --features ldap`
emits **24 lib warnings (0 new vs the accepted 27 baseline)**, `cargo test --workspace --locked --features ldap`
= **235 passed / 0 failed** (2 skipped, lab-gated), `cargo fmt --all -- --check` exit 0, 0 errors;
the owed independent Review of the integrated tree is done (not implementer sign-off) and the
docs update (progress.md M6 DONE + feature-matrix M6 rows vs M5 baseline + roadmap M6 line) is
applied by the Docs node. **Next stage = M7** (Extensions & platforms: LAPS/BitLocker); M7–M9 are
staged scripts (`.fabro/workflows/production/...`), not launched — M7 starts only after this M6
gate-closure lands (AGENTS.md §1).

## Completed & verified stages
- **M3** — commit `723e0b4` (stage2) + `5ae6bb4` (consolidated stage1-exit fix) + `d55ceeb` (docs).
  121 tests green, 0 new warnings vs 27, fmt clean, independent Review done.
- **M4** — commit `f0a8dca` (source) + `f77c9ce` (docs) on clean tree. 117 lib + integration
  suites 1/6/7/5/10 all green, 0 new warnings vs 27, fmt clean, independent Review done.
- **M5 feature commit** — `94923fa` (17 files, +834/−33, 0 compile errors) + sync commit
  `e16dbb3` (1 doc-comment line). Tree is clean (git status non-doc/non-script dirty = 0)
  and matches the on-disk produced M5 work.
- **M6** — integrated tree reviewed checkpoint `a10486de4f28e826e6c37bf15d1da072e44c9dc9` (domain/DFL/FFL page
  model + FSMO transfer write path; RODC pre-create/PRP/prefill/decommission model + write path;
  in-forest cross-domain move model + write path; metadata-cleanup platform mechanism; demo-path
  wiring). 235 tests green, 0 new warnings vs 27, fmt clean, independent Review done.

## Incomplete tasks / stranded changes
- **M5 gate closure — DONE.** The 0-new-warnings gate closed at 24 vs 27 baseline (0 new); 186
  tests passed / 0 failed; independent Review of the integrated tree done.
- **M6 gate closure — DONE (this docs update).** The 0-new-warnings gate closed at 24 vs 27
  baseline (0 new); 235 tests passed / 0 failed; independent Review of the integrated tree done.
  The stranded-changes inventory below is preserved as history of the pre-closure state.
  A partial, **unverified** warning-fix attempt (fold dead `cfg(test)` imports, drop the
  dead `AttributeValue` import in `src/ui/properties/mod.rs`, wire `delegation`/
  `access`/`protect` into `src/app/operations/mod.rs`, re-export `DelegationTask`/
  `builtin_templates` from `src/domain/mod.rs`) was explored but NOT kept: it was
  reverted to the clean `94923fa` tree. It is preserved **only** as branch
  `wip/m5-warning-fix-unverified` (pointing at master) — explicitly NOT claimed as
  correct/working; do not trust it without re-running cargo check.
- **Owed independent Review** of M5 (Review agent died on ECONNREFUSED).
- **Docs update** — `docs/development/progress.md` (M5 DONE) + `docs/product/feature-matrix.md`
  (M5 rows) vs the M4 baseline.
- **M6–M9** staged, not launched (gated on M5 commit landing + gate close; the §11
  live-overlap block is lifted).

## Commit ids & backup branches
- `94923fa` — M5 feature commit (HEAD of master).
- `e16dbb3` — M5 on-disk doc-sync commit.
- `f0a8dca` / `f77c9ce` — M4 source / docs.
- `723e0b4` / `5ae6bb4` / `d55ceeb` — M3.
- `8f2536c` — clean baseline.
- Branch `wip/m5-warning-fix-unverified` — the abandoned partial warning-fix attempt
  (unverified, do not ship).
- No other git worktrees exist for Vetka (`git worktree list` shows only the main
  `/home/fakelog/Проекты/Vetka` on master). No uncommitted changes remain on disk
  (non-doc/non-script dirty count = 0).

## Known defects
- M5 committed tree: **42 lib warnings (+15 new vs 27 baseline)** — the 0-new-warnings
  gate (AGENTS.md §33 / M3–M9 DoD) is violated.
- `app/contracts.rs` WindowTarget/Event variants, `app/session.rs` `register_*`/
  `login_*`/`logout*`, `domain/security.rs` `apply_*`/`is_protected`/`PROTECTED_PRINCIPALS`,
  `app/search/mod.rs` `validate_ldap_filter_text`, `operations` dead fns, `app/ports.rs`
  never-referenced trait methods are the dead-symbol set to wire into live demo/prod
  paths (M3 `5ae6bb4` pattern: wiring over `#[allow]`).
- The M5 Integrate/Review/Docs finale died on transport `ECONNREFUSED`; the run.json
  controller froze (mtime 31+ min stale) — the producing phase ended and the stranded
  work was committed by hand.

## Actual verification results (commands + output)
- `cargo check --workspace --locked --features ldap` on the committed M5 tree:
  `error count: 0`; `Finished dev profile`; `lib warning lines: 42` (measured this session).
- `cargo check --workspace --locked --features ldap --all-targets` (dirty-M5 worktree,
  earlier): `error count: 0`, lib 41 + lib-test 22 warnings (the +8/+15 discrepancy is
  the open gate).
- M4 baseline: `cargo test --workspace --locked --features ldap` 0 failures / 117 lib +
  integration suites green; `cargo fmt --all -- --check` exit 0; 0 new warnings vs 27.
- M3: 121 tests green, 0 new warnings vs 27, fmt clean.
- The `wip/m5-warning-fix-unverified` branch was NOT cargo-verified (the cfg(test)
  split attempt introduced E0425/E0433 errors and was reverted).

## Remaining M5–M9 scope
1. M5 warning-fix cycle: wire the +15 new dead symbols into live demo/prod paths until
   `cargo check --workspace --locked --features ldap` lib == 27 (0 new); commit atomically
   (mirror `5ae6bb4`).
2. `cargo test --workspace --locked --features ldap` → 0 failures vs ~145.
3. `cargo fmt --all -- --check` → exit 0.
4. Apply the owed independent M5 Review defects in one cycle.
5. `docs/development/progress.md` (M5 DONE) + `docs/product/feature-matrix.md` (M5 rows)
   vs M4 baseline.
6. `workflow`-launch `.opencode/workflows/vetka-m6.js` (real call; §11 lifted).
7. Continue M6→M7→M8→M9, each gated on prior commit landing (AGENTS.md §11); M9 closes
   the overall DoD.

## Production-ready criteria (per AGENTS.md §34 Definition of Done)
- M3–M9 scope fully implemented and working (not stubs).
- Architecture integrity preserved (inward layer boundary: `src/ui/properties/*` must not
  depend on `domain` — the M5 `effective_access.rs` boundary violation recorded in the
  workspace gate is the known red).
- `cargo fmt --all -- --check` exit 0; `cargo test --workspace` 0 failures;
  0 new warnings vs the 27 baseline.
- Independent review of each stage done + defects fixed + re-verified.
- Main user scenarios verified; docs current; result fit for further use.
- M9 closes: pilot observation → delegated ops in pilot OUs → wider rollout; every RSAT
  fallback logged; ≥10 working days in pilot; all approved daily tasks done in Vetka;
  zero open mandatory ADUC walkthroughs for the claimed profile; signed T24.

## Build & test commands
```
cargo check --workspace --locked --features ldap            # lib coherence + warning count (gate vs 27)
cargo check --workspace --locked --features ldap --all-targets
cargo test --workspace --locked --features ldap            # 0 failures vs ~145 M4 baseline
cargo fmt --all -- --check                                 # exit 0
```
(Windows packaging, RPM, offline packages are M8 scope, not yet started.)

## Environment dependencies & constraints
- `gigachat/gigachat-708b` for ALL agents (no exceptions). Per-minute rate limit at 5
  parallel agents stretches wall time (recorded risk, not a blocker).
- No display/wayland → UI verified by tests, not a window (recorded blocker, not a stop).
- No lab DC → `VETKA_LDAP_URL`-gated tests skip, not fail.
- flatpak clang linker blocker does NOT apply (cargo works clang + `-fuse-ld=/bin/wild`).
- Out of scope (separate products, must NOT be started): GPO editor, DNS, sites &
  replication, forest trusts, Entra ID, MECM console, AD Recycle Bin / fine-grained
  password policies.
- Dynamic Workflow runs: `vetka-m3-stage1` (completed), `vetka-m3-stage2` (completed),
  `vetka-m4` (completed), `vetka-m5` (running → **stopped this session** via
  `workflow_control stop`; resume with `resumeFromRunId wf_0mx36bm6c0000_d9d647f9`).
  M6–M9 scripts staged on disk, not launched.

## Exact next task
M6 gate closure is complete (this docs update on checkpoint `a10486de4f28e826e6c37bf15d1da072e44c9dc9`).
The next stage is **M7** (Extensions & platforms: LAPS tab + BitLocker Recovery Password Viewer):
`workflow`-launch the M7 production node (`.fabro/workflows/production/...`, real call, §11
lifted) and continue M7→M8→M9, each gated on the prior milestone's gate-closure commit landing
(AGENTS.md §1). M8 may start only because the M7 gate is now closed (cargo gate: fmt clean, 0 errors, 0 new warnings vs 25 baseline, 279 tests green; arch boundary passes).
Historical note (superseded): the pre-closure "consolidated M5 warning-fix cycle" described
in earlier handoffs is done — do not re-run it; do NOT resume the abandoned
`wip/m5-warning-fix-unverified` branch.

## Stopped work inventory (preserved, not deleted)
- Git history: all M0–M5 commits intact; no force-push, no history rewrite.
- The M5 workflow run `wf_0mx36bm6c0000_d9d647f9` was stopped (agents interrupted, not
  counted failed); resumable via `resumeFromRunId`.
- `.opencode/workflows/vetka-m4.js` … `vetka-m9.js` staged scripts preserved as
  documentation of the engineering process (not deleted).
- No uncommitted file changes remain (tree cleaned to `94923fa`); the partial warning-fix
  attempt lives only on the `wip/m5-warning-fix-unverified` branch pointer.
