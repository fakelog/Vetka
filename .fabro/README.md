# Vetka — Fabro autonomous engineering pipeline

Evidence-driven migration of the Vetka M3→M9 software engineering contract to an
autonomous **Fabro 0.254.0** workflow. This directory (`.fabro/`) is the Fabro
project root: it holds project configuration, the production workflow, the
reusable milestone child workflow, agent prompt bodies, and deterministic
(no-LLM) gate scripts.

> Status: **pipeline assembled and CLI-validated, NOT executed, NOT production
> ready.** The M5 exit gate is open (see "Known limitations"). The production
> workflow has **not** been launched — the migration task explicitly forbids
> executing it.

---

## 1. Pipeline architecture

Top-level `workflows/production/workflow.fabro` (`digraph VetkaProduction`)
sequences milestones **M5 → M6 → M7 → M8 → M9** in strict dependency order.
Each milestone is a **child workflow** (`shape=house`,
`stack.child_workflow="milestones/milestone.fabro"`) launched by a per-milestone
agent node (`m5`…`m9`) whose prompt (`prompts/m{N}-launch.md`) injects the
milestone identity, the prior commit, the hard-owned file set and the contract
into the child context.

Milestones run **sequentially**, never concurrently: each milestone owns files
the next milestone must not touch while live (hard file ownership; the AGENTS.md
inward layer boundary — no two implementers share a file; later milestones only
**append** new methods to `src/app/ports.rs`, never reorder earlier code).

Each milestone child (`digraph VetkaMilestone`) runs the same phase contract
(the legacy `vetka-m*.js` shape, migrated to the Fabro digraph form):

```
Discovery -> Implement A | B | C (parallel, hard file ownership) -> fan-in
-> Integrate (goal_gate) -> [Integrate Repair loop]
-> Independent Review -> [Review Repair loop] -> Docs
-> Cargo Verification Gate (goal_gate) -> [Cargo Repair loop]
-> Atomic Commit
```

Bounded repair loops: `max_visits` on the gate nodes (Integrate 4, Cargo gate 4)
and on each repair node (3). `goal_gate=true` on Preflight, M5 Baseline,
Integrate and Cargo gate; each has a `retry_target` so an exhausted gate resolves
to its bounded repair node instead of silently passing. Graph `stall_timeout`
is `1800s` (30 min without an event cancels the run). Graph `max_node_visits=0`
(unlimited for normal runs); per-node `max_visits` overrides bound the loops.

The top-level graph also carries Preflight → M5 Baseline entry gates (both
`goal_gate`, script nodes, `retry_policy="none"`, `max_visits=3`) with repair
agent fallbacks, and a `milestone_failed` / `final_review` → `handoff` exit path.

### Node-type mapping (Fabro 0.254.0)

| Shape | Handler | Use here |
|---|---|---|
| `Mdiamond` / id `start` | start | single entry |
| `Msquare` / id `exit` | exit | single terminal |
| `box` (default) | agent (multi-turn LLM + tools) | implement/review/integrate/docs/commit/launch agents |
| `parallelogram` | command (shell script, no LLM) | `preflight.sh`, `capture-baseline.sh`, `cargo-gate.sh` |
| `tripleoctagon` | parallel fan-in | `implement_fan_in` |
| `house` | stack.manager_loop (child workflow) | `m5`…`m9` |

## 2. Workflow structure

```
.fabro/
├── project.toml                                  # env vetka-local, model gigachat-708b/provider litellm, PR disabled/draft
├── fabro-capabilities.md                        # Fabro 0.254.0 capability reference (evidence basis)
├── migration-state.md                           # recovered M3→M9 state, open gates, owed work
└── workflows/
    ├── production/
    │   ├── README.md                            # per-workflow README (already present)
    │   ├── workflow.fabro                       # top-level M5→M9 sequencer + preflight/baseline gates  (14 nodes, 20 edges)
    │   ├── workflow.toml                        # run config (env vetka-local, model/provider pinned)
    │   ├── milestones/milestone.fabro           # reusable per-milestone child workflow                (15 nodes, 19 edges)
    │   ├── prompts/                             # agent prompt bodies (one per node role)
    │   │   ├── discovery.md                     # reuses docs instead of restating requirements
    │   │   ├── implement-a/b/c.md
    │   │   ├── integrate.md / integrate-repair.md
    │   │   ├── review.md / review-repair.md
    │   │   ├── docs.md / cargo-repair.md / final-commit.md
    │   │   ├── m5/m6/m7/m8/m9-launch.md         # per-milestone scope + owned file set
    │   │   ├── final-review.md / handoff.md / milestone-failed.md
    │   │   └── preflight-repair.md / baseline-repair.md
    │   └── scripts/                             # deterministic command nodes (no LLM), executable
    │       ├── preflight.sh                     # fabro/cargo/git/model reachability + tree cleanliness
    │       ├── capture-baseline.sh              # prior-milestone commit presence + no live writers
    │       └── cargo-gate.sh                    # cargo fmt/check/test gate vs the 27-warning baseline
    └── (hello, bootstrap — Fabro-initialized defaults)
```

All `@prompts/...` and `@../prompts/...` file references resolve. Child-workflow
paths (`milestones/milestone.fabro`) and script paths resolve relative to the
parent graph file. `fabro validate` confirms both graphs (see §10).

## 3. Exact launch command

```bash
fabro run .fabro/workflows/production/workflow.fabro
```

- Environment `vetka-local` (local provider, **no sandbox** — trusted workflow
  only), model `gigachat-708b`, provider `litellm`.
- PR creation is disabled/draft (`[run.pull_request] enabled=false, draft=true`);
  the pipeline uses git checkpoint branches, not PRs.
- The run directory is a git repo and runs are **not** `--dry-run`, so Fabro
  checkpoints automatically as git commits (see §5).

Do **not** run this command as part of the migration task — execution is
explicitly out of scope here.

## 4. Monitoring instructions

- `fabro ps` — list runs / status.
- `fabro events <RUN> -f` — follow the event stream live.
- `fabro logs <RUN>` — node/agent output.
- `fabro inspect <RUN>` — run state, context, visit counts.
- `fabro resume <RUN>` — resume a stopped run (restores context, visit counts,
  retry state; continues from `next_node_id`; no workflow file or flags needed).
- `fabro rewind <RUN>` / `fabro fork <RUN>` — rewind/fork a **terminal** run
  from a checkpoint (archives source / creates an independent replacement run).
- `fabro dump --output <DIR> <RUN>` — export `events.jsonl` + projections.
- Stall watchdog: graph `stall_timeout="1800s"`; node `max_visits` bounds the
  repair loops (Integrate 4, each repair 3; Cargo gate 4, repair 3).
- Model reachability is best-effort checked by the Preflight script
  (`fabro model test --provider litellm --model gigachat-708b`); a failure there
  is logged non-blocking, but an unreachable provider will fail the agent nodes
  at runtime.

## 5. Recovery instructions

Checkpoints are **automatic git commits** (the run dir is a git repo and runs are
not `--dry-run`). After every completed node Fabro writes two branches from the
run's recorded base SHA, inside a per-run worktree (the original working
directory is untouched; the worktree is removed on completion):

- `fabro/run/{run_id}` — file changes, one commit per completed node with
  structured trailers `Fabro-Run`, `Fabro-Completed`, `Fabro-Checkpoint`.
- `fabro/meta/{run_id}` — orphan branch holding the `run.json` projection,
  `graph.fabro`, and `stages/{rank:03}-{node_id}@{visit}/` trace files.

`[run.checkpoint] exclude_globs` (git pathspec `:(glob,exclude)`) can exclude
files from checkpoint staging; `skip_git_hooks` bypasses local commit hooks for
checkpoint commits.

The Preflight command node **refuses to start** on a tree with non-`.fabro`
uncommitted source changes, so a checkpoint base always includes verified
progress. Uncommitted working-tree changes are NOT included in the worktree base
(Fabro logs a warning).

Recovery CLI: `fabro resume <RUN>` (continue), `fabro rewind <RUN>` /
`fabro fork <RUN>` (terminal runs only), `fabro attach <RUN>`, `fabro approve /
fabro deny` for pending human gates (none modeled in this pipeline — it runs
unattended end-to-end).

## 6. Model and provider configuration

- **Project default** — `.fabro/project.toml`:
  `[run.model] name="gigachat-708b", provider="litellm"`; environment
  `vetka-local` (`[environments.vetka-local] provider="local"`).
- **Per-workflow override** — `.fabro/workflows/production/workflow.toml`
  repeats the same model/provider so a production run is pinned regardless of
  machine settings. `[run.pull_request] enabled=false, draft=true`.
- **Graph attributes** — `default_model="gigachat-708b"`,
  `default_provider="litellm"`, `default_fidelity="compact"` (compact artifacts
  between stages).
- **Machine settings** — `~/.fabro/settings.toml` carries the `gigachat-708b`
  litellm model (context_window 1000000, max_output 8192, tools=true) and
  provider `base_url http://192.168.1.202:4000/v1`; `fabro doctor` reports the
  sandbox and Brave web search not configured (warnings only).
- **Model fallbacks** can be added under `[run.model] fallbacks = [...]` if the
  litellm provider is unreachable. Auth (401), invalid request (400), context
  length (413) and content-filter errors are never retried nor failed over —
  only transient/quota errors fail over.
- Verified this session: `fabro model test --provider litellm --model gigachat-708b`
  → `ok`.

## 7. Resource limits

- **Environment** `vetka-local` = `provider="local"` — no docker/daytona
  sandbox. This is a trusted-workflow configuration; the host working tree is
  used (via a per-run git worktree).
- **Stall watchdog** — graph `stall_timeout="1800s"` (30 min without an event
  → run canceled).
- **Visit limits** — graph `max_node_visits=0` (unlimited for normal runs);
  per-node `max_visits` overrides bound the loops: Preflight/Baseline gates 3,
  their repairs 2; Integrate gate 4 / repair 3; Review repair 3; Cargo gate 4 /
  repair 3.
- **Goal gates** — Preflight, M5 Baseline, Integrate, Cargo gate are
  `goal_gate=true` with a `retry_target`, so an exhausted gate routes to its
  bounded repair node instead of silently passing; if a gate exhausts retries
  with no target the run fails.
- **LLM retries** — 3 attempts, 1s initial, 2x backoff, 60s cap, jittered, per
  model call (transient only). Turn-level retries up to 3. Node retries per
  policy (the gate scripts use `retry_policy="none"` so a deterministic script
  failure routes immediately to its repair agent).
- **Node `timeout`** not set on any node (engine defaults apply). MCP
  `startup_timeout` 10s / `tool_timeout` 60s defaults (no MCP servers configured
  in this pipeline).

## 8. Known limitations

- **M5 exit gate is OPEN** (verified this session, not just handoff claim):
  `cargo check --workspace --locked --features ldap` → 0 errors but **42
  `^warning:` lines ≈ +14 new vs the accepted 27 baseline**; and
  `cargo test --workspace --locked --features ldap` → **`architecture_layer_dependencies_stay_inward` FAILED**
  (`ui/properties/effective_access.rs depends on domain` — the known M5 inward
  layer-boundary violation). `cargo fmt --all -- --check` is clean (exit 0).
  The M5 milestone's first job is the warning-fix cycle that must re-derive the
  dead-symbol set from `cargo check` output (do not trust a stale list) and wire
  symbols into live demo/prod paths until lib == 27, then clear the boundary
  violation, then 0 test failures.
- **No display/wayland** in this environment → UI is verified by tests, not a
  window.
- **No lab DC** → `VETKA_LDAP_URL`-gated tests skip, not fail; skipped tests
  must never be reported as passed (the cargo-gate script counts only real
  failures).
- **Out of scope** (separate products, must NOT be started): GPO editor, DNS,
  sites & replication, forest trusts, Entra ID, MECM console, AD Recycle Bin /
  fine-grained password policies.
- The abandoned `wip/m5-warning-fix-unverified` branch must not be resumed
  as-is; the fix is re-derived from the clean `7058151`/`94923fa` tree and
  cargo-verified before committing.
- `fabro validate` does **not** reject unknown node attributes (DOT passthrough),
  so a misspelled custom attribute name will not fail validation — the graph's
  `max_visits`/`retry_target`/`goal_gate` spellings were confirmed by reading
  the files, not by a validator error.
- Retry-count documentation is internally inconsistent (the Fabro "Nodes &
  Stages" page lists `standard` as 5s initial; the "Failures" page lists 200ms
  initial). The gate scripts use `retry_policy="none"` so this does not affect
  the deterministic nodes; treat exact LLM retry counts as "verify on a real
  run".
- Docs are stale at handoff: `docs/development/progress.md` still reads "the
  current milestone is M3" with no M5 DONE section; `docs/product/feature-matrix.md`
  M5 rows still read `missing | M5`. The M5 Docs node owns updating these.
- The M6–M9 legacy scripts (`.opencode/workflows/vetka-m{6..9}.js`) are staged
  but **not migrated** to Fabro digraph form — the production pipeline's child
  workflow is generic and parameterized by the per-milestone launch prompts, so
  no per-milestone `.fabro` graph is required; the launch prompts carry the
  owned file sets.

## 9. External acceptance requirements

- **M9 closes the overall DoD**: pilot observation → delegated ops in pilot OUs
  → wider rollout; every RSAT fallback logged with reason; ≥10 working days in
  pilot (weekends excluded, clock stub-overridable); all approved daily tasks
  done in Vetka; zero open mandatory ADUC walkthroughs for the claimed profile;
  signed T24 (demo-path signature marker, no real key).
- **Independent Review per milestone** (not implementer self-sign-off); defects
  fixed in one bounded cycle; re-verified.
- **Cargo gate for every milestone** (enforced by `scripts/cargo-gate.sh`):
  `cargo fmt --all -- --check` exit 0; `cargo check --workspace --locked
  --features ldap` warning count ≤ 27 (0 new vs baseline); `cargo test
  --workspace --locked --features ldap` 0 failures. Skipped tests are never
  counted as passed.
- **Inward layer boundary preserved**: `src/ui/properties/*` must not depend on
  `domain` (the M5 `effective_access.rs` violation must be cleared as part of
  M5 gate closure).
- **Never reduce the original product scope. Never bypass mandatory acceptance
  criteria.** Each stage ADDs, never reverts, earlier-stage changes.

## 10. Validation confirmation

The production workflow passed **actual CLI validation** this session
(`fabro 0.254.0 (497aaba 2026-06-04)`):

```
$ fabro validate .fabro/workflows/production/workflow.fabro
Workflow: VetkaProduction (14 nodes, 20 edges)
Graph: .fabro/workflows/production/workflow.fabro
Validation: OK

$ fabro validate .fabro/workflows/production/milestones/milestone.fabro
Workflow: VetkaMilestone (15 nodes, 19 edges)
Graph: .fabro/workflows/production/milestones/milestone.fabro
Validation: OK
```

Both graphs parse and validate clean. The three gate scripts pass `bash -n`
syntax checks and are executable. The model provider connectivity test passes
(`fabro model test --provider litellm --model gigachat-708b` → `ok`). The git
working tree has no non-`.fabro` uncommitted source changes (Preflight's
cleanliness precondition is satisfied).

**Not** verified (no live run was launched — the task forbids executing the
production workflow): actual LLM node execution, checkpoint branch creation in
this repo, retry backoff timings in practice, and a real end-to-end `fabro run`.
The cargo gate's own success path was exercised only to measure the current M5
state (it currently fails: +14 warnings and 1 failing architecture test), not
as a passing pipeline gate.

## 11. Unresolved issues (honest)

1. **M5 gate open** — +14 new cargo warnings vs the 27 baseline and the
   `architecture_layer_dependencies_stay_inward` test failure. This is the
   exact next work item; until it lands and is cargo-verified, no later
   milestone is launchable.
2. **Owed M5 docs** — progress.md / feature-matrix.md / roadmap.md M5 rows not
   yet updated.
3. **Owed M5 independent Review** — the legacy opencode Review agent died on
   transport ECONNREFUSED; no Fabro review has run.
4. **`cargo test`/`cargo fmt` full-run baseline** — `cargo fmt` verified clean
   this session; the full `cargo test` suite has 147 passing + 1 failing
   (architecture) — the "0 failures" claim for M4-era tests is superseded by
   the current failing test.
5. **M6–M9 not started** — none of the contract-named source files exist on
   disk; they are genuinely not started, not merely unclaimed.
6. **No `AGENTS.md` on disk** — the inward-layer / file-ownership / cargo-gate
   rules are carried in the session prompt and in the launch prompts, not in a
   repo file Fabro would auto-inject via `project_memory`. The pipeline relies
   on the prompt bodies to enforce them.
7. **Production readiness NOT claimed** — the workflow is assembled and
   CLI-validated only. It has never been executed; the open M5 gate and the
   unverified live-run behavior above must be resolved before any production
   claim.
