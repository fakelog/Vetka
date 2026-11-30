# Vetka production engineering pipeline (Fabro 0.254.0)

The executable Fabro form of the Vetka M3→M9 engineering contract. It closes the
open M5 exit gate, then delivers M6→M7→M8→M9 in strict dependency order, with
independent review, bounded repair loops, deterministic cargo gates and git
checkpoints. It does not modify application source itself; child agent nodes do
the implementation inside their owned file sets.

## Architecture

Top-level `workflow.fabro` sequences milestones. Each milestone is a child
workflow (`milestones/milestone.fabro`) launched via `stack.child_workflow`,
parameterized by context the parent's launcher node injects.

Per-milestone phases (mirrors the legacy `.opencode/workflows/vetka-m*.js`
contract):

```
Discovery -> Implement A | B | C (parallel, hard file ownership) -> fan-in
-> Integrate (goal_gate) -> [Integrate Repair loop]
-> Independent Review -> [Review Repair loop] -> Docs
-> Cargo Verification Gate (goal_gate) -> [Cargo Repair loop]
-> Atomic Commit
```

Milestones run SEQUENTIALLY because each owns files the next milestone must not
touch while live (hard file ownership, AGENTS.md inward layer boundary — no two
implementers share a file; later stages only append NEW methods to
`src/app/ports.rs`, never reorder earlier code).

## Workflow structure

```
.fabro/workflows/production/
├── workflow.fabro            # top-level M5->M9 sequencer + preflight/baseline gates
├── workflow.toml             # run config (environment vetka-local, model gigachat-708b/provider litellm)
├── milestones/milestone.fabro  # reusable per-milestone child workflow
├── prompts/                  # agent prompt bodies (one per node role)
│   ├── discovery.md          # reuses docs instead of restating requirements
│   ├── implement-a/b/c.md
│   ├── integrate.md / integrate-repair.md
│   ├── review.md / review-repair.md
│   ├── docs.md
│   ├── cargo-repair.md / final-commit.md
│   ├── m5/m6/m7/m8/m9-launch.md   # per-milestone scope + owned file set
│   ├── final-review.md / handoff.md / milestone-failed.md
│   └── preflight-repair.md / baseline-repair.md
└── scripts/                  # deterministic (no-LLM) command nodes
    ├── preflight.sh          # fabro/cargo/git/model reachability + tree cleanliness
    ├── capture-baseline.sh   # prior-milestone commit presence + no live writers
    └── cargo-gate.sh         # cargo fmt/check/test gate vs the 27-warning baseline
```

All `@prompts/...` and `@../prompts/...` file references resolve and validate.

## Launch command

```
fabro run .fabro/workflows/production/workflow.fabro
```

Environment `vetka-local` (local provider, no sandbox), model `gigachat-708b`,
provider `litellm` (from `.fabro/project.toml` + `workflow.toml`). PR creation is
disabled/draft (the pipeline uses git checkpoint branches, not PRs).

## Monitoring

- `fabro ps` / `fabro events <RUN> -f` / `fabro logs <RUN>` / `fabro inspect <RUN>`
- Resume a stopped run: `fabro resume <RUN>` (restores context, visit counts,
  retry state; continues from `next_node_id`).
- Rewind/fork a terminal run: `fabro rewind <RUN>` / `fabro fork <RUN>`.
- Stall watchdog: graph `stall_timeout` = 1800s; node `max_visits` bounds the
  repair loops (Integrate 4, each repair 3; Cargo gate 4, repair 3).

## Recovery

Checkpoints are automatic git commits (run dir is a git repo, not `--dry-run`):
after every node fabro writes two branches — `fabro/run/{run_id}` (file changes,
one commit per completed node with `Fabro-Run`/`Fabro-Completed`/`Fabro-Checkpoint`
trailers) and `fabro/meta/{run_id}` (orphan branch: `run.json` projection,
`graph.fabro`, `stages/{rank:03}-{node_id}@{visit}/` traces). The original
working directory is untouched (a worktree is created per run and removed on
completion). `run.checkpoint.exclude_globs` / `skip_git_hooks` are available if
a checkpoint must exclude files or bypass local hooks.

The Preflight command node refuses to start on a tree with non-`.fabro`
uncommitted source changes, so a checkpoint base always includes verified
progress.

## Model and provider configuration

- Project default: `.fabro/project.toml` `[run.model] name="gigachat-708b",
  provider="litellm"`; environment `vetka-local` (local provider).
- Per-workflow override: `.fabro/workflows/production/workflow.toml` repeats the
  same model/provider so a production run is pinned regardless of machine
  settings.
- Graph `default_model="gigachat-708b"` / `default_provider="litellm"` /
  `default_fidelity="compact"` (compact artifacts between stages).
- Model fallbacks can be added under `[run.model] fallbacks = [...]` if the
  litellm provider is unreachable; auth/400/413/filter errors are never retried.

## Resource limits

- Local provider (trusted workflow; no docker/daytona sandbox).
- Graph `stall_timeout="1800s"` (30 min no-event → run canceled).
- Graph `max_node_visits=0` (unlimited for normal runs); per-node `max_visits`
  overrides bound the repair loops.
- `goal_gate=true` on Preflight, M5 Baseline, Integrate and Cargo Gate; each has
  a `retry_target` so an exhausted gate resolves to its bounded repair node
  instead of silently passing.

## Known limitations

- No display/wayland in this environment → UI verified by tests, not a window.
- No lab DC → `VETKA_LDAP_URL`-gated tests skip, not fail; never reported as
  passed.
- M5 gate was open at handoff (≈+14 new warnings vs the 27 baseline); the M5
  milestone's first job is the warning-fix cycle that must re-derive the dead-
  symbol set from `cargo check` output (do not trust a stale list) and wire
  symbols into live demo/prod paths until lib == 27.
- Out of scope (separate products, must NOT be started): GPO editor, DNS, sites
  & replication, forest trusts, Entra ID, MECM console, AD Recycle Bin /
  fine-grained password policies.
- The abandoned `wip/m5-warning-fix-unverified` branch must not be resumed
  as-is; the fix is re-derived from the clean tree and cargo-verified.

## External acceptance requirements

- M9 closes the overall DoD: pilot observation → delegated ops in pilot OUs →
  wider rollout; every RSAT fallback logged with reason; ≥10 working days in
  pilot (weekends excluded, clock stub-overridable); all approved daily tasks
  done in Vetka; zero open mandatory ADUC walkthroughs for the claimed profile;
  signed T24 (demo-path signature marker, no real key).
- Independent Review per milestone (not implementer self-sign-off); defects
  fixed in one bounded cycle; re-verified.
- Cargo gate for every milestone: `cargo test --workspace --locked --features
  ldap` 0 failures, `cargo fmt --all -- --check` exit 0, 0 new warnings vs 27.
- Never report skipped tests as passed. Never reduce the original product
  scope. Never bypass mandatory acceptance criteria.
- Inward layer boundary preserved: `src/ui/properties/*` must not depend on
  `domain` (the M5 `effective_access.rs` boundary violation must be cleared as
  part of M5 gate closure).
