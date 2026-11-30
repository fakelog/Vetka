# Vetka Fabro production pipeline

The production entry point is `.fabro/workflows/production/workflow.toml`.
It selects Fabro environment `vetka-local`, the `litellm` provider, and
`gigachat-708b`. Pull-request creation is disabled.

## Milestone execution

`workflow.fabro` expands five instances of `milestones/milestone.fabro`
in order. Every instance runs in the same Fabro checkout. A deterministic
entry check requires the expected open milestone and the prior gate-closure
commit on the current Git history. A feature commit alone does not satisfy
this check. M5 has a dedicated AdminSDHolder implementation step in addition
to the common implementation steps.

Implementers run sequentially with separate file ownership. Parallel branch
isolation and integration of all branch changes remain to be verified on the
installed engine. The graph runs the Cargo gate before independent review.
Each repair passes the build/test floor and the full gate before review.
After documentation updates, the commit stage reruns the Cargo gate and
records the checked tree and pass count. The next milestone depends on
this recorded checkpoint.

The Cargo log paths and test totals appear in each command stage. A lab
skip is excluded from the pass count. The M4 warning baseline is preserved.
`scripts/test-gate-scenarios.sh` exercises gate and checkpoint behavior against
controlled Cargo output and temporary Git history.

## Launch and recovery

Run on a committed checkout with Fabro 0.254.0 (497aaba), a working Fabro
server and the configured local LiteLLM provider. Verify multi-turn tool
calling before launching:

```bash
fabro model test --provider litellm --model gigachat-708b --deep
fabro validate .fabro/workflows/production/workflow.fabro
fabro run .fabro/workflows/production/workflow.toml --detach
```

Keep the returned run ID. Use `fabro inspect <RUN>`, `fabro events <RUN>`,
and `fabro logs <RUN>` to see progress and the failed stage. Recover an
interrupted run with `fabro resume <RUN>` after resolving the blocker.
Use `fabro rewind <RUN> --list` or `fabro fork <RUN> --list` to inspect
recoverable checkpoints for a terminal run. Do not start a second writer
against a milestone already in progress. The current entry point starts
at M5 and refuses a fresh run if M5 is already closed.

## Verification status

The installed CLI accepts the flattened graph. A production run, branch
isolation, runtime skill and MCP activation, and recovery from interruption
still need runtime verification. In the managed workspace, starting a
Fabro API listener was denied and LiteLLM was unreachable. M5 remains
open until the Cargo warning baseline and independent review are satisfied.

Real DC effective access, lab LDAP, Kerberos, and pilot rollout remain
external acceptance items. See AGENTS.md and docs/development/HANDOFF.md
for the project criteria and remaining product work.
