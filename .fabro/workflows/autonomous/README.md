# Universal autonomous development workflow for Vetka

`fabro run .fabro/workflows/autonomous/workflow.toml` runs one arbitrary user
goal end-to-end on the real Vetka tree. It is the single entry point the
operator is expected to use. It reuses the production milestone graph's
bounce/repair loops and the recovery command nodes verbatim; it adds three
capabilities the production graph did not have:

1. **CHANGES_REQUIRED is an ordinary transition, not a terminal failure.**
   The review node already routes `CHANGES_REQUIRED:` to `review_repair`, but
   nothing downstream guaranteed the repair loop terminates. The autonomous
   graph makes the repair budget explicit (`review_repair.max_visits=3`,
   `cargo_verify.max_visits=4`, `cargo_repair.max_visits=3`), the same
   constants the production graph's README documents, and adds a bounded
   `completion_check` command node before `docs` that refuses to advance while
   the milestone's mandatory acceptance criteria are unmet — so a "review
   approved but the cargo gate never actually ran green" state can never
   reach `final_commit`.
2. **Task-completeness check.** Before `docs` and again before
   `final_commit`, a command node runs `python3 scripts/completion-check.py`
   which reads the Discovery output the milestone's Discovery stage already
   writes under the Git directory (`vetka-recovery/<milestone>-discovery.md`)
   and verifies every assigned file has a non-empty diff against the captured
   dependency baseline, every assigned module is declared in its parent
   `mod.rs`, and the Discovery's own "acceptance criteria" list has an
   evidence line for each item. A missing file, an undeclared module, or a
   criterion without evidence fails the node and routes back to the repair
   loop.
3. **Durable project memory + dynamic milestone planning.** The graph writes a
   structured JSON memory file under the Git directory (`vetka-memory.json`)
   at every checkpoint (baseline resolved, discovery done, each implementer
   done, integrate done, gate passed, review approved, docs done, committed).
   A new run reads it back on entry so the LLM stages know what already
   landed. The Discovery prompt is additionally instructed to re-derive the
   active milestone from the live tree (via `capture-baseline.sh --active`),
   to decompose the goal into the milestone's A/B/C file assignment when the
   goal is not one of the pre-staged M7–M9 scopes, and to update the roadmap
   section of `docs/development/roadmap.md` when the goal implies a new
   milestone row. This keeps the pre-staged M7/M8/M9 launch prompts as the
   default path but lets an arbitrary goal re-plan without editing the graph.

## Persistence across agent crashes and API failures

The recovery command nodes (`recovery/route.py`) are reused unchanged. They
already classify the terminal error of a failed stage into `protocol`,
`blocked`, `source`, `infra`, `agent`, `unknown`; snapshot HEAD / git status /
a binary tracked diff under `.git/vetka-recovery/<run-id>/`; retry up to
three primary attempts plus one backup deployment (attempt 4); and fail
closed (route to `stop`) for `source`, `blocked` and `unknown`. The autonomous
graph does not weaken that contract — it adds the same bounded retry budget
to the `discovery`, `implement_a/b/c`, `integrate`, `cargo_repair`,
`review_repair` and `docs` stages by importing the same milestone sub-graph.

## Running it

```bash
cd /home/fakelog/Проекты/Vetka
fabro run .fabro/workflows/autonomous/workflow.toml \
    --goal '<произвольная цель>' \
    --environment vetka-local --provider litellm
```

The preflight still requires a committed checkout, Fabro 0.254.0, cargo on
PATH, `AGENTS.md` and the cargo-gate baseline file. Use
`--dry-run --no-upgrade-check` to verify graph wiring without an LLM backend.
The full command is also printed by `bash .fabro/workflows/autonomous/launch.sh`.
