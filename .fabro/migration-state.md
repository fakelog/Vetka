# Vetka → Fabro migration state

Recovered 2026-11-30. Evidence-backed snapshot; prior agent claims are marked
`[claim]` when not re-verified this session. No application source was modified.

## 0. Environment basis

- `fabro` CLI present: `0.254.0 (497aaba 2026-06-04)` at `~/.fabro/bin/fabro`.
- `.fabro/` initialized: `project.toml` (env `vetka-local`, model `gigachat-708b`/
  provider `litellm`, PR disabled/draft), `workflows/hello`, `workflows/bootstrap`.
  `workflows/bootstrap/workflow.fabro` **is the currently running recovery task**
  (goal text matches verbatim). No `vetka-m*.fabro` workflow exists yet — the
  legacy `.opencode/workflows/vetka-m*.js` scripts are staged but **not migrated**
  to the Fabro digraph format.
- No `AGENTS.md` file on disk (referenced by handoff/roadmap §11/§33/§34; rules
  are carried in the session prompt only). `docs/development/HANDOFF.md` is the
  operative handoff.

## 1. Git / working tree (verified)

- `HEAD = 7058151 build: initialize Fabro engineering pipeline` (master, clean tree).
- History contains the landed milestones: `94923fa` (M5 feature), `f0a8dca`/`f77c9ce`
  (M4), `723e0b4`/`5ae6bb4`/`d55ceeb` (M3), `8f2536c` (clean baseline).
- `wip/m5-warning-fix-unverified` points at `94923fa` — an **ancestor** of master,
  not at master. It is stale and was never cargo-verified (the cfg(test) split
  produced E0425/E0433 and was reverted). Do not resume it as-is.
- The M5 opencode run `wf_0mx36bm6c0000_d9d647f9` was stopped (ECONNREFUSED on the
  Integrate/Review/Docs finale); resumable only in the legacy opencode engine, not
  Fabro.

## 2. Verified build/test state (re-run this session)

- `cargo check --workspace --locked --features ldap` → **0 errors**, `Finished dev
  profile`. `grep -c '^warning:'` = 42 (≈41 actual lib warnings + 1 summary line),
  i.e. **≈+14 new vs the accepted 27 baseline** → the 0-new-warnings gate
  (AGENTS.md §33 / M3–M9 DoD) is **open**. Confirms HANDOFF's "gate not closed"
  claim (it cited 42/+15; the count drifts by one but the conclusion is identical).
- `cargo test --workspace --locked --features ldap` and `cargo fmt --all -- --check`
  were **not re-run** this session (test compile timed out). Treat "0 failures /
  fmt clean" as `[claim]`, owed.
- M5 compiles clean (0 errors) — verified.

## 3. What is actually on disk (verified, not trusted from commit messages)

M5 source **present**:
`src/domain/{security,effective_access,adminsd,delegation}.rs`,
`src/ui/properties/{security,effective_access}.rs`,
`src/app/operations/{access,protect,delegation}.rs` (note: landed as
`delegation.rs`; the M5 contract names `delegate.rs` — naming variance, file
exists), `src/app/ports.rs` (method appends).

M6–M9 source **absent** (none of the contract-named files exist):
`domain/{domain,rodc,move,laps,bitlocker,ext}.rs`, `operations/{fsmo,rodc,
metadata_cleanup,cross_domain_move,laps,bitlocker}.rs`, `app/{matrix,load,
ext_inventory,clean_machine,safety_invariants,pilot,pilot_ops,rsat_fallback,
pilot_clock,t24,daily_tasks,walkthroughs}.rs`, `packaging/*`, `ui/{ext,
accessibility}.rs`, `i18n.rs`. → M6–M9 are genuinely **not started**, not merely
unclaimed.

Docs **stale** (verified): `docs/development/progress.md` line 7 still reads
"the current milestone is **M3**" and has no M5 DONE section;
`docs/product/feature-matrix.md` rows 28–30 (ACL editor / Effective Access /
Delegation wizard) still read `missing | M5` — not updated to done-demo. The M5
docs update is genuinely owed.

## 4. M5 — exact remaining scope (the active milestone; gate NOT closed)

Feature work landed in `94923fa` (17 files, +834/−33, 0 compile errors) but the
exit gate is open. Owed, in order:

1. **Warning-fix cycle** (the exact next task). Wire the ≈+14 new dead symbols
   into live demo/prod paths until `cargo check --workspace --locked --features
   ldap` lib == 27 (0 new); commit atomically (mirror the `5ae6bb4` pattern:
   wiring over `#[allow]`). Dead-symbol set `[claim, from HANDOFF, not
   re-derived]`: `app/contracts.rs` WindowTarget/Event variants, `app/session.rs`
   register_*/login_*/logout*, `domain/security.rs` apply_*/is_protected/
   PROTECTED_PRINCIPALS, `app/search/mod.rs` validate_ldap_filter_text,
   `operations` dead fns, `app/ports.rs` never-referenced trait methods.
2. `cargo test --workspace --locked --features ldap` → 0 failures (vs ~145 M4
   baseline) — owed, unverified.
3. `cargo fmt --all -- --check` → exit 0 — owed, unverified.
4. Independent **Review** of the M5 diff (Review agent died on ECONNREFUSED);
   apply defects in one cycle — owed.
5. **Docs update**: `progress.md` M5 DONE section + commit hash; `feature-matrix.md`
   M5 rows (ACL editor / effective access / delegation / AdminSDHolder) →
   done-demo / partial-lab-gated vs the M4 baseline; `roadmap.md` M5 line; M6
   remains next — owed.
6. Then `workflow`-launch the M6 stage (real call; §11 live-overlap block is
   lifted).

Do **not** resume `wip/m5-warning-fix-unverified` — re-derive the fix from the
clean `94923fa`/`7058151` tree and verify with cargo check before committing.

## 5. M6 — staged, not launched

Script `.opencode/workflows/vetka-m6.js` exists (not migrated to `.fabro`).
Gated on M5 commit landing + gate close. Scope (3 implementer jobs, all files
absent on disk):
- A Domain/DFL/FFL pages + FSMO transfer (RID/PDC/Infrastructure) with confirm
  naming the target role; forest roles (Schema/Domain-Naming) surfaced as
  not-in-this-milestone, never silently dropped. Files: `domain/domain.rs`,
  `ui/properties/domain.rs`, `operations/fsmo.rs` (all NEW).
- B RODC pre-create + PRP (allow/deny cache, cached/Authenticated list) + pre-fill
  cache + decommission wizard branches (not a plain delete). Files:
  `domain/rodc.rs`, `ui/properties/rodc.rs`, `operations/rodc.rs` (NEW).
- C Metadata cleanup for removed DC (platform mechanism, NOT plain LDAP delete) +
  in-forest cross-domain move (type, rights, RID-Master both domains). Files:
  `operations/metadata_cleanup.rs`, `operations/cross_domain_move.rs`,
  `domain/move.rs` (NEW).
Exit = same cargo gate (0 failures, fmt 0, 0 new warnings vs 27) + independent
Review + docs (progress M6 DONE, feature-matrix domain/DC/RODC/FSMO rows,
roadmap M6 line, handoff next = M7).

## 6. M7 — staged, not launched

Script `vetka-m7.js` exists. Gated on M6 landing. Scope (files absent):
- A LAPS tab: read/copy/expiry/expire-now; encrypted-variant rights.
  `domain/laps.rs`, `ui/properties/laps.rs`, `operations/laps.rs` (NEW).
- B BitLocker Recovery Password Viewer: multi-key, first-8-chars search, forest,
  delegated-operator refusal naming the operator. `domain/bitlocker.rs`,
  `ui/properties/bitlocker.rs`, `operations/bitlocker.rs` (NEW).
- C EXT inventory (displaySpecifiers/taskpads/Exchange pages/corporate commands);
  each mandatory extension = real tested scenario OR explicit gap-with-owner;
  component-failure isolation wrapper (one failing extension must not break the
  window). `domain/ext.rs`, `app/ext_inventory.rs`, `ui/ext.rs` (NEW).
Same cargo gate + Review + docs (next = M8).

## 7. M8 — staged, not launched

Script `vetka-m8.js` exists. Gated on M7 landing. Scope (files absent):
- A Version/role matrix + load harness + accessibility (keyboard nav, visible
  focus, contrast) + localization catalog + corporate config. `app/matrix.rs`,
  `app/load.rs`, `ui/accessibility.rs`, `i18n.rs`, `app/corporate_config.rs` (NEW).
- B Signed Windows package + signed RPM + install/update/rollback + offline
  packages (demo-path signature marker stub; no real key). `packaging/windows.rs`,
  `packaging/rpm.rs`, `packaging/install.rs`, `packaging/offline.rs` (NEW).
- C Clean-machine reference comparison + 4 safety invariants each with a refusing
  path that names the violated invariant (no data loss / no secret disclosure /
  no false-successful write / no blocking divergence; never a silent pass).
  `app/clean_machine.rs`, `app/safety_invariants.rs` (NEW).
Same cargo gate + Review + docs (next = M9).

## 8. M9 — staged, not launched (final stage; closes the M3→M9 DoD)

Script `vetka-m9.js` exists. Gated on M8 landing. Scope (files absent):
- A Pilot observation recorder + delegated-ops executor scoped to pilot OUs +
  wider-rollout emitter (delegated op outside a pilot OU refused, names the OU;
  rollout only after the 10-working-day clock). `app/pilot.rs`,
  `app/operations/pilot_ops.rs` (NEW).
- B Every RSAT fallback logged with reason + ≥10-working-day pilot clock
  (weekends excluded, stub-overrideable) + signed T24 record (demo-path signature
  marker). `app/rsat_fallback.rs`, `app/pilot_clock.rs`, `app/t24.rs` (NEW).
- C Approved daily-task set with "done in Vetka" tracker + mandatory ADUC
  walkthrough registry with zero-open assertion for the claimed profile (0 for
  fully-covered, non-zero otherwise). `app/daily_tasks.rs`, `app/walkthroughs.rs`
  (NEW).
Same cargo gate + Review + docs. M9 closes: pilot observation → delegated ops in
pilot OUs → wider rollout; every RSAT fallback logged; ≥10 working days in pilot;
all approved daily tasks done in Vetka; zero open mandatory ADUC walkthroughs for
the claimed profile; signed T24.

## 9. Cross-cutting invariants (from AGENTS.md / HANDOFF, apply to M5–M9)

- Each stage **ADDs, never reverts** earlier-stage changes; file ownership is hard
  (no two implementers share a file; later stages append NEW methods to
  `app/ports.rs`, never reorder earlier code).
- Cargo gate identical for every stage: `cargo test --workspace --locked
  --features ldap` 0 failures, `cargo fmt --all -- --check` exit 0, **0 new
  warnings vs the 27 baseline** (M5 currently fails this: ≈+14 new).
- Independent Review per stage (not implementer self-sign-off) → defects fixed →
  re-verified.
- `inward layer boundary`: `src/ui/properties/*` must not depend on `domain` (the
  M5 `effective_access.rs` boundary violation recorded in the workspace gate is
  the known red — must be cleared as part of M5 gate closure).
- Out of scope (separate products, must NOT be started): GPO editor, DNS, sites &
  replication, forest trusts, Entra ID, MECM console, AD Recycle Bin /
  fine-grained password policies.
- No display/wayland → UI verified by tests, not a window. No lab DC →
  `VETKA_LDAP_URL`-gated tests skip, not fail. Model `gigachat/gigachat-708b` for
  all agents.

## 10. Recommended next action

On the clean `7058151` tree: run the consolidated **M5 warning-fix cycle** (§4.1)
— re-derive the dead-symbol set from `cargo check` output (do not trust the
HANDOFF list blind), wire into live demo/prod paths until lib == 27, then
`cargo test` (0 failures) + `cargo fmt` (exit 0), then the owed independent M5
Review + docs update, and commit atomically. Only after M5's gate is closed and
its commit lands does M6 become launchable (and the legacy `vetka-m6.js` should
be migrated to `.fabro/workflows/vetka-m6.fabro` digraph form as part of standing
up the Fabro pipeline).
