Prepare .fabro/workflows/production/README.md containing:

- Pipeline architecture (top-level workflow.fabro sequencing M5->M9, each
  milestone a child workflow via milestones/milestone.fabro; phases per
  milestone: Discovery -> parallel file-owned Implement A/B/C -> fan-in ->
  Integrate (goal_gate) -> bounded repair -> independent Review -> bounded
  repair -> Docs -> Cargo gate (goal_gate) -> bounded repair -> Atomic
  Commit).
- Workflow structure (list the .fabro files, the prompts/ dir, the scripts/
  dir).
- Exact launch command: fabro run .fabro/workflows/production/workflow.fabro
  (environment vetka-local, model gigachat-708b, provider litellm).
- Monitoring instructions (fabro ps / fabro events / fabro logs / fabro
  inspect; resume a stopped run with fabro resume <RUN>).
- Recovery instructions (checkpoints are automatic git commits on
  fabro/run/{run_id} + fabro/meta/{run_id} branches; rewind/fork for terminal
  runs; the stall_timeout is 1800s).
- Model and provider configuration (project .fabro/project.toml +
  workflows/production/workflow.toml).
- Resource limits (local provider, no sandbox; stall_timeout 1800s;
  goal_gate + retry_target on Integrate and Cargo gate bounded to max_visits).
- Known limitations (no display/wayland — UI verified by tests; no lab DC —
  VETKA_LDAP_URL-gated tests skip not fail; M5 gate open at +14 new warnings
  vs 27 baseline at handoff time; out-of-scope products must NOT be started:
  GPO editor, DNS, sites & replication, forest trusts, Entra ID, MECM
  console, AD Recycle Bin / fine-grained password policies).
- External acceptance requirements (M9 DoD closure; independent review per
  milestone; cargo gate 0 failures / fmt 0 / 0 new warnings vs 27; never
  report skipped tests as passed; never reduce product scope; never bypass
  mandatory acceptance criteria).

Confirm the production workflow passed actual CLI validation (fabro validate).
Report unresolved issues honestly. Do not claim production readiness.
Preserve all existing application source code. Do not execute the production
workflow.

Write technical documentation in English. Provide a concise final report in
Russian.
