# Fabro 0.254.0 capability reference

Evidence basis: installed CLI `fabro 0.254.0 (497aaba 2026-06-04)` at
`~/.fabro/bin/fabro`; docs fetched from the matching commit
`497aaba` (`docs/public` tree in `fabro-sh/fabro`); behavior cross-checked
with `fabro validate` on real `.fabro` files in this project. Project
discovery is NOT repeated here — see `.fabro/migration-state.md`.

## 1. Execution model

Fabro is a workflow engine that reads a **digraph** (`.fabro`, Graphviz DOT
subset), walks nodes from the single `start` node, dispatches each node to a
handler, collects an **outcome**, selects the next edge, and **checkpoints**
after every stage. Two interfaces share one engine: direct CLI (`fabro run`)
and the HTTP server + web UI (`fabro server start`).

Author-time inputs: (1) the `.fabro` graph, (2) an optional run-config TOML
(`workflow.toml` / `run.toml`), (3) credentials (server vault or shell env).

Parse/validate: parse DOT → validate graph (exactly one start, one exit, all
edges valid) → apply model stylesheet → merge run config + CLI flags
(CLI > run TOML > `.fabro/project.toml` > `~/.fabro/settings.toml` > graph
attributes > built-in defaults).

Only `digraph` is supported — `graph` (undirected) and `strict` are rejected.
The graph name is required. Semicolons are optional. `//` line and `/* */`
block comments are supported (inside quoted strings they are literal text).

## 2. Node types (shape → handler)

| Shape | Handler | Purpose |
|---|---|---|
| `Mdiamond` (or node id `start`/`Start`) | start | Entry point. Exactly one required. No incoming edges. |
| `Msquare` (or id `exit`/`Exit`/`end`/`End`) | exit | Terminal. Exactly one required. No outgoing edges. |
| `box` (default) | agent | Multi-turn LLM with tools (bash, file edit, grep, glob, web_search, web_fetch, sub-agents, MCP). Runs until the model stops calling tools. |
| `tab` | prompt | Single LLM call, no tools. Same attrs as agent (`prompt`, `reasoning_effort`, `max_tokens`, …). |
| `parallelogram` | command | Runs a shell script in the sandbox, captures output to context (`command.output`, blob-refed). Attrs: `script` (shell, default) or `language="python"`. |
| `hexagon` | human | Human-in-the-loop gate. Outgoing edge labels are the options (`[A] Approve` style accelerator keys stripped for matching). Fails closed when unanswered. |
| `diamond` | conditional | Routes by edge `condition` expressions. Always succeeds; engine picks the edge. |
| `component` | parallel (fan-out) | Spawns concurrent branches, each an isolated context copy. Attrs: `join_policy` (`wait_all` default / `first_success`), `max_parallel` (default 4). |
| `tripleoctagon` | parallel.fan_in | Merges branch results into `parallel.fan_in.*` context keys (`best_id`, `best_outcome`, `best_head_sha`). |
| `insulator` | wait | Pauses `duration` (e.g. `"30s"`, `"2m"`; ms/s/m units). |
| `house` | stack.manager_loop (sub-workflow) | Runs a child `.fabro` inside the same run (see §7). |

The `type` attribute can override the shape mapping explicitly. Nodes not
declared are auto-created when referenced in edges. Chained edges
(`A -> B -> C`) expand to individual edges sharing attributes. Subgraphs
(`cluster_*`) scope node/edge defaults; a subgraph `label` becomes a CSS
class on its nodes (lowercased, non-alphanumeric stripped).

## 3. Node attributes

All nodes: `label`, `shape`, `type`, `class` (space-separated, for
stylesheets), `timeout` (duration, e.g. `900s`), `max_visits` (per-node
override of graph `max_node_visits`), `max_retries`, `retry_policy`
(`none`/`standard`/`aggressive`/`linear`/`patient`), `retry_target`,
`fallback_retry_target`, `goal_gate` (bool), `auto_status` (bool),
`allow_partial` (bool), `selection` (`deterministic` default / `random`).

Agent/prompt only: `prompt` (inline or `@path/to/file.md` reference; `~` and
`..` supported), `reasoning_effort` (`low`/`medium`/`high`, default `high`),
`max_tokens`, `fidelity` (see §9), `thread_id`, `model`, `provider`,
`project_memory` (bool, default true — injects AGENTS.md/CLAUDE.md-style docs),
`output_schema` (`"routing"` built-in, `@file.json` JSON Schema, or inline
object), `output_retries` (default 2), `backend` (`api` default / `acp`),
`acp.command` / `acp.config` (mutually exclusive; ACP stdio agent backend;
local + docker sandboxes only, not daytona).

Command only: `script`, `language` (`"shell"` default / `"python"`).

Wait only: `duration` (required).

Human only: `question_type` (`yes_no`/`confirmation`/`multiple_choice`/
`multi_select`/`freeform`), `human.default_choice` (target node on timeout).

Sub-workflow only: `stack.child_workflow` (file path, resolved relative to
parent), `stack.child_dot_source` (inline DOT alternative), `manager.poll_interval`
(default `45s`), `manager.max_cycles` (default 1000), `manager.stop_condition`
(condition expression; when true the child is cancelled early).

Validation rules enforced by `fabro validate`: exactly one start/exit; all
nodes reachable; no incoming-to-start / outgoing-from-exit; edge targets
exist; conditions parse; stylesheet valid; LLM nodes have `prompt`;
`@file` refs exist; conditional nodes have multiple conditioned outgoing
edges; retry targets exist; goal gates have retry config (`goal_gate_has_retry`
lint); `thread_id` requires `fidelity="full"`; known handler types only.
Unknown attributes are not rejected (DOT passthrough), so typos in custom
attribute names will NOT error at validate time — rely on the lints above.

## 4. Edge attributes and conditional transitions

Edges: `label` (display text + human-gate option matching), `condition`
(boolean expression), `weight` (int tiebreak, higher wins, default 0),
`fidelity` (override for this transition), `thread_id` (override for this
transition), `loop_restart` (bool; marks a loop-restart edge), `freeform`
(bool; on human-gate edges accepts free text instead of fixed choices).

Transition selection order (deterministic by default):
1. condition match → highest `weight` wins (lexical target-id tiebreak);
2. `preferred_label` (human gate selection or agent routing directive);
3. `suggested_next_ids` (agent routing directive);
4. unconditional fallback edges (weight then lexical).
No match → workflow halts with an error.

Condition grammar (evaluated against stage outcome + run context):

```
Expr ::= OrExpr
OrExpr ::= AndExpr ('||' AndExpr)*
AndExpr ::= UnaryExpr ('&&' UnaryExpr)*
UnaryExpr ::= '!' UnaryExpr | Clause
Clause ::= Key Op Value | Key          (bare key = truthiness check)
Op ::= '=' | '!=' | '>' | '<' | '>=' | '<=' | 'contains' | 'matches'
```

Keys: `outcome` (`succeeded`/`failed`/`partially_succeeded`/`skipped`),
`preferred_label`, `context.KEY`, or bare `KEY` (shorthand context lookup).
Bare key = truthy (non-empty, not `"false"`, not `"0"`). `&&` binds tighter
than `||`. `selection="random"` on a node switches tiebreaking to
weighted-random (edges with weight ≤ 0 count as 1); **cannot be combined with
conditional edges on the same node** (validation rejects it).

Agent/prompt nodes can emit routing directives as the last JSON object in
their response: `preferred_next_label`, `suggested_next_ids` (ordered list),
`context_updates` (merged into run context). No special config needed — the
engine scans LLM output automatically; the prompt must instruct the model to
emit the JSON.

## 5. Parallel execution

Fan-out node (`shape=component`) spawns one concurrent branch per outgoing
edge; each branch gets an isolated deep copy of the context. Fan-in
(`shape=tripleoctagon`) collects results, available downstream as
`parallel.fan_in.best_id` / `best_outcome` / `best_head_sha`. `join_policy`
controls when the merge proceeds: `wait_all` (default — wait for every
branch) or `first_success` (proceed as soon as one branch succeeds).
`max_parallel` caps concurrent branches (default 4). Command/agent failures
inside branches produce `partially_succeeded` at the merge under `wait_all`.

## 6. Subworkflows vs imports vs child runs (three distinct mechanisms)

- **Imports** (`validate [import="./other.fabro"]`) — parse-time graph
  expansion. Imported nodes are prefixed `placeholder.local_id`; the
  placeholder's `start`/`exit` sentinels are discarded and edges rewired.
  Placeholder attributes that propagate as defaults to every imported node:
  `model`, `provider`, `reasoning_effort`, `speed`, `backend`, `acp.command`,
  `acp.config`, `fidelity`, `max_retries`, `thread_id` (plus `class` is
  unioned). Any other placeholder attribute poisons the import
  (`import_error`). Empty imports (start→exit only) bypass cross-wiring, but
  not when edges carry semantic attributes. No runtime boundary — imported
  nodes behave like native nodes.
- **Sub-workflows** (`shape=house`, `stack.child_workflow` /
  `stack.child_dot_source`) — a child workflow engine inside the **same
  run**: shares the parent's run ID and event stream, but has its own
  checkpoints, artifacts, and run directory. Context flows parent→child as a
  clone and child→parent as a diff merge. `manager.max_cycles` safety limit;
  `manager.stop_condition` can cancel the child early.
- **Child runs** (`fabro run child.fabro --parent <RUN>`, or the agent tool
  `fabro_run_create` when `[run.agent] fabro_tools = true`) — separate
  durable runs with their own workflow/lifecycle/sandbox/checkpoints/outputs,
  linked by `parent_id`. Parent-generated children may enter `pending` with
  `approval_required` (operator gate against recursive launch). CLI:
  `fabro ps --parent <RUN>`, `fabro parent link/unlink`.

Rule of thumb: sub-agents = small in-stage delegation; imports = graph
reuse with no runtime boundary; sub-workflows = reusable child engine in one
run; child runs = independently manageable durable runs.

## 7. Goal gates

`goal_gate=true` on a node makes its success mandatory: when the workflow
reaches the exit node, every goal gate must have finished `succeeded` or
`partially_succeeded` (so `allow_partial=true` lets an exhausted-retry gate
still pass). Otherwise the run fails even though execution reached exit.

On gate failure Fabro resolves a retry target, in order: node `retry_target`
→ node `fallback_retry_target` → graph `retry_target` → graph
`fallback_retry_target`. No target → run fails with "goal gate unsatisfied
for node X and no retry target". `fabro validate` warns when a goal gate has
no retry target (`goal_gate_has_retry`). Retry-target resolution is also used
by the failure-escalation path (§10).

## 8. Retry policies

Three independent retry layers:
1. **LLM retries** — inside every model call (transient API errors only):
   3 attempts, 1s initial, 2x backoff, 60s cap, 0.5–1.5x jitter; respects
   `Retry-After` (fails if > 60s).
2. **Turn-level retries** — dropped streams retry the same agent turn up to
   3 times, preserving history and replaying partial output.
3. **Node retries** — re-execute the whole handler, per policy:

| Policy | Max attempts | Initial delay | Backoff |
|---|---|---|---|
| `none` | 1 | — | — |
| `standard` | 5 | documented 200ms (see note) | 2x exponential |
| `aggressive` | 5 | 500ms | 2x exponential |
| `linear` | 3 | 500ms | 1x constant |
| `patient` | 3 | 2s | 3x exponential |

All node-retry delays get 0.5–1.5x jitter and cap at 60s. `max_retries="N"`
without a policy uses the default backoff (documented as 5s initial, 2x
exponential). Resolution order: node `retry_policy` → node `max_retries` →
graph `default_max_retries` (documented default 3; the dot-language reference
also lists the graph attribute default as 0 — treat the effective default as
"3 standard-style attempts" per the execution/failures pages and verify with
a real run if the exact count matters). Only retryable (transient) errors
consume attempts; deterministic errors fail immediately without consuming
attempts. `allow_partial=true` promotes exhausted-retry outcomes to
`partially_succeeded`; `auto_status=true` overrides any non-succeeded/
non-skipped outcome to `succeeded` after the retry loop (retries still run).

Model fallbacks (`[run.model] fallbacks = ["gemini", "openai"]` or
`"provider/model"`, bare alias, or bare provider token; `"..." ` splices the
inherited list) switch providers on transient error or quota exhaustion —
quota errors fail over but are not retried against the same provider; auth
(401), invalid request (400), context length (413), content filter are never
retried nor failed over.

## 9. Context management

Run context = shared key-value store, starts empty. Each stage's outcome
merges context updates; downstream nodes see all prior updates.

Handler-written keys: agent/prompt → `last_stage`, `last_response` (first
200 chars), `response.{node_id}` (full text) + arbitrary `context_updates`
from the model's JSON response. Command → `command.output` (always finalized
to a `blob://sha256/...` ref; materialized as a runtime-only `file://` under
`{run_dir}/runtime/blobs/` locally or `{workdir}/.fabro/blobs/` in sandboxes).
Human gate → `human.gate.selected/label/text`, `human.gate.<node>.question/
answer/label`. Fan-in → `parallel.fan_in.*`. Engine-managed `internal.*`
keys (run_id, work_dir, fidelity, thread_id, node_visit_count,
retry_count.{node}, outcome, failure_class, failure_signature,
preferred_label, current_node, graph.goal, graph.{attr}) are excluded from
preambles.

Agents have **no tool to query context directly**. Context reaches agents via
the **preamble** injected before the node prompt, controlled by **fidelity**
(precedence: edge `fidelity` > node `fidelity` > graph `default_fidelity` >
implicit `compact`):

| Fidelity | Behavior |
|---|---|
| `full` | No preamble; same conversation thread (requires `thread_id`) |
| `compact` | Nested-bullet summary with handler details (default) |
| `summary:high` | Detailed per-stage Markdown report |
| `summary:medium` | ~1500-token target, outcomes + notable findings |
| `summary:low` | ~600-token target, outcomes per stage |
| `truncate` | Goal + run ID only |

`thread_id` groups nodes into one shared LLM session (full context
continuity); requires `fidelity="full"` (validation enforces). On resume from
a checkpoint, the first node's `full` fidelity degrades to `summary:high`
(the in-memory conversation thread no longer exists).

**Context compaction** is always on, no user config: after every assistant
turn the engine estimates tokens (1 per 4 chars); over 80% of the model's
context window it summarizes older turns (preserving the last 6 verbatim)
via an LLM call into a `[Context Summary]` system message (Goal / Progress /
Key Decisions / Failed Approaches / Open Issues / Next Steps / File
Operations). Compaction failures are non-fatal (Agent.Warning, session
continues uncompacted).

Templates: `{{ goal }}`, `{{ inputs.NAME }}`, `{{ vars.NAME }}` (server
variables), `{{ env.NAME }}` (config strings / HTTP hook headers only — NOT
workflow/prompt templates). `{% include "partial.md" %}` supported (static
paths only, relative to the template file, nestable). Templates are rendered
once, after parse; they cannot appear in graph syntax, node IDs, edges,
`import` paths, `@file` paths, or child-workflow paths. Undefined variables
render empty + `template_undefined_variable` diagnostic (warning in
`validate`, error in run-style commands). Escape with `{% raw %}...{% endraw %}`.

## 10. Failure handling, loop detection, checkpoints & recovery

Failure classes (drive retry, circuit breaker, edge routing):
`transient_infra`, `deterministic`, `budget_exhausted`, `compilation_loop`,
`canceled`, `structural`. `failure_class` is written to context after each
stage and is routable in edge conditions.

Escalation path on node failure: LLM retries → turn-level retries → provider
failover (if configured) → node retries (policy) → edge routing
(`condition="outcome=failed"`) → retry_target / fallback_retry_target → run
failure. Immediate termination also for: node visit limit exceeded, circuit
breaker tripped, loop-restart blocked (non-transient crossing a
`loop_restart=true` edge), goal gate unsatisfied with no retry target, stall
timeout, cancellation.

Loop detection: (a) **node visit limits** — graph `max_node_visits` (0 =
unlimited for normal runs; dry-run default 10); per-node `max_visits`
overrides it (takes precedence over the graph value and the dry-run default);
(b) **tool-call pattern detection** inside agent sessions — last 10 turns
checked for repeating patterns of length 1/2/3, injects a steering warning
message instead of failing; (c) **failure signatures** (normalized
fingerprint `node|class|message`, message lowercased/hex→`<hex>`/digits→`<n>`/
truncated 240 chars) with a circuit breaker at 3 repeats
(`loop_restart_signature_limit`, configurable; only `deterministic` +
`structural` tracked; counts never reset on success — intentional).
`loop_restart=true` edges restart the workflow from the target node and are
guarded: only `transient_infra` may cross them.

Stall watchdog: `stall_timeout` graph attribute, default `1800s` (30 min),
0 disables. No events for that long → run canceled.

**Checkpoints** (automatic when run dir is a git repo and not `--dry-run`;
skipped for non-git dirs and in-place runs with checkpointing disabled):
after every node, Fabro writes two branches — `fabro/run/{run_id}` (file
changes, one commit per completed node with structured trailers `Fabro-Run`,
`Fabro-Completed`, `Fabro-Checkpoint`) and `fabro/meta/{run_id}` (orphan
branch: `run.json` projection, `graph.fabro`, `stages/{rank:03}-{node_id}@{visit}/`
trace files). `[run.checkpoint] exclude_globs` (git pathspec
`:(glob,exclude)` syntax) excludes files from staging; `skip_git_hooks`
bypasses local commit hooks for checkpoint commits. Sandbox runs clone the
GitHub origin and push both branches when `push` is configured
(`[run.run_branch]` / `[run.meta_branch]` enabled/push).

Recovery CLI: `fabro resume <RUN>` (restores context, visit counts, retry
state; continues from `next_node_id`; no workflow file or flags needed),
`fabro rewind <RUN> [node|node@visit|@ordinal] --list` (terminal runs only;
archives the source, creates a replacement run at the checkpoint),
`fabro fork <RUN> [target] --list` (new independent run from a checkpoint,
original kept), `fabro attach <RUN>`, `fabro events <RUN> (-f follow,
--since, -n tail, -p pretty)`, `fabro logs <RUN>`, `fabro inspect <RUN>`,
`fabro dump --output <DIR> <RUN>` (events.jsonl + projections).
Uncommitted working-tree changes are NOT included in the worktree base (Fabro
logs a warning); `fabro steak`, `fabro graph`, `fabro artifact`, `fabro
approve/deny`, `fabro wait --timeout/--interval`, `fabro preflight`, `fabro
create`, `fabro start`, `fabro rm`, `fabro archive/unarchive`, `fabro pr
create/link/unlink/view/merge/close`, `fabro parent link/unlink`,
`fabro system info/prune/df/events/repair`.

## 11. Git isolation

Every local run in a git repo: records current HEAD as base SHA → creates
branch `fabro/run/{run_id}` at that SHA → adds a worktree at
`{run_dir}/worktree` → executes inside the worktree. The original working
directory stays untouched; the worktree is removed on completion. Docker and
Daytona are clone-based providers (repo cloned into the sandbox; checkpoint
git ops run there; branches pushed to origin when configured). Human gates
and checkpoint commits inside sandboxes have signing disabled. `fabro rewind`
/ `fabro fork` operate on durable run-store checkpoints (server-backed), not
on rebuilt metadata branches.

## 12. MCP integration

Fabro is both an MCP server and an MCP client.

Server: `fabro mcp start` (stdio), `fabro mcp config` (prints client JSON),
`fabro mcp init {claude,cursor,windsurf}`. Run-management tools exposed:
`fabro_run_create` (always parents created runs to the current run when
called by a workflow agent; `parent_id` must match), `fabro_run_search`,
`fabro_run_get`, `fabro_run_interact` (start/approve/deny/message/interrupt/
cancel/archive/unlink/inspect/answer), `fabro_run_gather` (wait for terminal
states), `fabro_run_pair` (pair with an active API-mode agent stage),
`fabro_run_events`. Opt-in for workflow agents via `[run.agent]
fabro_tools = true` (separate from `permissions` and from external MCP
servers). `fabro_run_create` always creates child runs of the current run.

Client: `[run.agent.mcps.<name>]` (run config) or `[cli.exec.agent.mcps.<name>]`
(user config) define servers; three transports:

| Transport | Key fields | Notes |
|---|---|---|
| `stdio` | `command` (argv) or `script`, `env`, `startup_timeout` (default `10s`), `tool_timeout` (default `60s`) | Host child process |
| `http` | `url`, `protocol` (`streamable_http` default / `sse`), `headers`, timeouts | Remote servers |
| `sandbox` | `command`/`script`, `port`, `protocol`, `env`, timeouts | Server inside the workflow sandbox (e.g. Playwright); needs preview-URL provider (Daytona) |

Tools are registered as `mcp__{server}__{tool}` (special chars → underscores),
indistinguishable from built-in tools to the LLM. Startup failures are logged
and skipped per-server (non-blocking). `tool_timeout` bounds each call.
Protocol: MCP client via `rmcp` SDK (`2025-03-26`), identifies as `fabro-mcp`;
supports tool listing/invocation, server logging, progress, resource updates,
cancellation notifications. Non-text content (image/audio/resource) is
replaced with `[image content]` etc.; `is_error: true` results returned as
errors to the LLM.

## 13. Model configuration

Built-in catalog (from `fabro model list` on this machine): anthropic
(claude-opus-4-8/4-7/4-6, sonnet-4-6/4-5, haiku-4-5), openai (gpt-5.5,
gpt-5.5-pro, gpt-5.4, gpt-5.4-mini, gpt-5.4-pro), gemini (3.1-pro-preview,
3.1-pro-preview-customtools, 3.5-flash, 3-flash-preview, 3.1-flash-lite),
kimi (k2.5), zai (glm-4.7), minimax (m2.5), inception (mercury-2), litellm
(`gigachat-708b`, the project default), venice (uncensored-1-2,
uncensored-role-play). `fabro model test` verifies provider connectivity
(`--provider`, `--model`, `--deep` multi-turn tool-use test, `-j` concurrency).

Configuration layers (highest wins): node-level stylesheet > CLI flags
(`--model`, `--provider`, `--environment`) > run config TOML > project
`.fabro/project.toml` > machine `~/.fabro/settings.toml` > graph attributes
(`default_model`/`default_provider`) > built-in defaults.

Stylesheet (`model_stylesheet` graph attribute, CSS-like): selectors
`*` (0) < shape (1) < `.class` (2) < `#nodeid` (3); properties `model`,
`provider`, `reasoning_effort`, `speed` (`fast`), `backend` (`api`/`cli`/
`acp`). Same-specificity → last rule wins. Explicit node attributes always
override stylesheets.

`[run.model]`: `name` (id or alias), `provider` (optional, auto-inferred),
`fallbacks` (ordered list; `"..." ` splices inherited), `[run.model.controls]`
`reasoning_effort` (low/medium/high/xhigh/max as the model allows), `speed`.
Provider defaults when nothing specified: anthropic→claude-sonnet-4-6,
openai→gpt-5.5, gemini→gemini-3.5-flash, kimi→kimi-k2.5, zai→glm-4.7,
minimax→minimax-m2.5, inception→mercury. `default=true` marks the normal
selection default; `small_default=true` marks the cheap utility model (run
titles); if a provider has no small default, falls back to its normal default.

Custom providers: `[llm.providers.<id>] adapter="openai_compatible"`,
`base_url`, `auth.credentials = ["env:NAME"|"vault:NAME"]`, `header =
{custom="Header-Name"}` (default bearer), `extra_headers` (`{env=...}`,
`{vault=...}`, `{literal=...}`), `agent_profile` (anthropic/openai/gemini),
`billing_policy` (openai/anthropic/gemini/none). Models under
`[llm.models.<id>]`: `provider`, `api_id` (name sent to the API), `family`,
`default`/`small_default`, `aliases`, `estimated_output_tps`, `limits`
(`context_window`, `max_output`), `features` (`tools`, `vision`, `reasoning`,
`reasoning_effort`, `prompt_cache`, `effort`), `controls` (`reasoning_effort`,
`speed`), `costs` (`input_cost_per_mtok`, `output_cost_per_mtok`,
`cache_input_cost_per_mtok`, per-speed overrides). LiteLLM ships as a
disabled provider entry — enable `[llm.providers.litellm] enabled = true`
plus `[llm.models.<id>] provider="litellm"` blocks (this project's
`~/.fabro/settings.toml` does exactly that for `gigachat-708b`).
Ollama also ships disabled (no auto-discovery; add explicit model blocks,
`OLLAMA_API_KEY=ollama` works locally).

## 14. Resource limits and environments

Environments are reusable desired configuration; sandboxes are the concrete
runtime instance created per run. Built-in default: `default` = docker
`buildpack-deps:noble`, cpu 2, memory 4GB. Providers: `local` (no isolation —
trusted workflows only), `docker` (default, clone-based), `daytona`
(cloud VM, clone-based, preview URLs for sandbox MCP transport).

`[run.environment] id = "<slug>"` selects; `[environments.<slug>]` defines:
`provider` (required), `image.docker` (docker image; daytona rejects),
`image.dockerfile` (inline or `{ path = "Dockerfile" }`; daytona snapshot),
`resources.cpu`/`memory`/`disk` (best-effort hints; unsupported fields warn
and continue), `network.mode` (`allow_all`/`block`/`cidr_allow_list`; local
cannot enforce block/CIDR, docker cannot enforce CIDR allow-lists),
`network.allow` (CIDRs), `lifecycle.preserve`/`stop_on_terminal`/`auto_stop`
(daytona, e.g. `"30m"`), `labels` (merge by key), `volumes` (whole-list
replace), `env` (merge by key; values literal or `{{ env.VARNAME }}` whole or
substring; missing host vars are a hard error).

Run-level sparse overrides under `[run.environment.*]` apply to the selected
environment only. `[run.clone] enabled = false` starts docker/daytona with an
empty workspace (prepare steps then clone/create files). `[run.prepare.steps]`
(`script` or `command` argv, `env`) run before the workflow; any nonzero exit
aborts the run before start. `[run.artifacts] include = [...]` globs collect
files after each stage (opt-in; off when absent). `[run.pull_request]`
(`enabled`/`draft`/`auto_merge`/`merge_strategy`) opens a GitHub PR on success
(requires configured GitHub App; `[run.integrations.github.permissions]`
requests scoped token, upper-bounded by the app's granted permissions).
`[run.notifications.<name>]` Slack routes per raw event name (`run.started`,
`run.completed`, `run.failed`; `run.failed` only on terminal failure).
`[[run.hooks]]` (`id`, `name`, `event` e.g. `run_start`/`run_complete`/
`stage_start`/`stage_complete`, `script`/`command`, `matcher` regex on node
id or handler type, `blocking`, `timeout` default `60s`, `sandbox` default
true) run shell commands on lifecycle events.

Timeouts: node `timeout` (duration), agent turn budgets and loop detection,
stall watchdog (graph `stall_timeout`, default 1800s), MCP `startup_timeout`
(default 10s) and `tool_timeout` (default 60s), hook `timeout` (default 60s),
`fabro wait --timeout`/`--interval`, interview `timeout_seconds` +
`human.default_choice`. `[run.checkpoint]` `exclude_globs`/`skip_git_hooks`.

## 15. Human-in-the-loop

`hexagon` nodes pause the run; outgoing edge labels are the options
(`[A]`-style accelerators stripped for matching); `freeform=true` edges accept
open text; `question_type` overrides the question kind; `human.default_choice`
names the target used when the question times out (no default → stage
retries). Interviewers: console (TTY widgets, line-based fallback on piped
stdin), web queue (API server + web UI, Slack buttons use it under the hood),
auto-approve (`--auto-approve` flag: YesNo/Confirmation→Yes,
MultipleChoice/MultiSelect→first option, Freeform→"auto-approved"). **Human
gates fail closed**: `Interrupted`/`Skipped`/EOF do not count as approval and
only continue down an explicitly modeled `condition="outcome=failed"` edge or
a `retry_target`. Steering (`fabro steer <RUN> [TEXT]`, `--text-stdin`,
`--interrupt`) is separate: async, non-blocking, injected as a user-role
message at the next LLM turn drain point; `--interrupt` cancels the in-flight
API-mode round first. Use gates for designed decision points, steering for
reactive course corrections.

## 16. Verified vs. documented (audit trail)

Verified on the installed CLI this session:
- `fabro validate` accepts the project's `hello` and `bootstrap` workflows
  (bootstrap uses `graph[goal]`, `rankdir=TB`, `shape=Mdiamond/Msquare`,
  default agent nodes, `shape=parallelogram` + `script`, `goal_gate=true`,
  `retry_target`, `retry_policy="none"`, `max_visits=4/3`, edge `label` and
  `condition="outcome=succeeded"`).
- `fabro validate` rejects: conditional node with all-conditional outgoing
  edges and no unconditional fallback (`all_conditional_edges`); goal gate
  without retry target (`goal_gate_has_retry`); `thread_id` without
  `fidelity="full"` (`thread_id_requires_fidelity_full`); unresolvable
  `stack.child_workflow` path (read error).
- Unknown node attributes are NOT rejected by validation (DOT passthrough) —
  a misspelled custom attribute name will not fail validation.
- `fabro graph` renders SVG (`--format svg`, `-o`, `-d lr|tb`,
  `--allow-invalid`); `fabro model list/test`, `fabro doctor`, `fabro mcp
  config/init/start`, `fabro settings`, `fabro workflow create/list`,
  `fabro events/logs/resume/rewind/fork/wait/steer/ask/preflight/dump/
  inspect/attach/approve/deny/archive/unarchive/pr/parent/secret/variable/
  sandbox/repo/provider/system` all present in this build's help output.
- `~/.fabro/settings.toml` carries the `gigachat-708b` litellm model
  (context_window 1000000, max_output 8192, tools=true, reasoning=false,
  vision=false) and provider `base_url http://192.168.1.202:4000/v1`,
  `server.listen 127.0.0.1:32276`, GitHub token configured; `fabro doctor`
  reports sandbox and Brave web search not configured (warnings only).

Documented (from the version-matched `docs/public` tree) but not executed
against a live run this session: actual LLM node execution, retry backoff
timings in practice, checkpoint branch creation in this repo (no live run
was launched — the task forbids executing the production workflow), MCP
tool registration with a real server, daytona/docker sandbox creation.

Known internal doc inconsistencies (recorded, not invented): the retry
preset table on the "Nodes & Stages" page lists `standard` as "5s initial,
2x exponential" while the "Failures" page lists the same preset as "200ms
initial, 2x exponential" (the Failures page is the detailed execution
reference and matches the "default backoff 5s initial" note for bare
`max_retries`); the dot-language reference lists graph `default_max_retries`
default as 0 while the Failures page says 3. Treat exact retry counts as
"verify on a real run" rather than asserted fact.
