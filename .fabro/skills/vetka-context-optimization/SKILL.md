---
name: vetka-context-optimization
description: Use when writing prompts, skills, or Fabro workflow content; packing context for milestone agents; deciding what to inline vs reference; naming/describing a new skill. Triggers on context, prompt bloat, token budget, compaction, fidelity, inline vs reference, skill description, discovery.
---

# Vetka Context Optimization

Keeping the Fabro milestone agents' context small and accurate. This is the
repo's concrete context discipline — the generic skill-authoring rules live in
`superpowers:writing-skills` (follow it for SKILL.md form; the Iron-Law
subagent pressure-test cycle is heavyweight and is adapted away here: these
skills are verified by objective repo checks listed in each, not by fabricated
pressure runs).

## The pattern the pipeline already uses (copy it)

The Discovery prompt (`.fabro/workflows/production/prompts/discovery.md`)
**reuses docs instead of restating requirements** — it points at the
authoritative files and tells the agent to read them, not re-summarize:
`.fabro/migration-state.md`, `docs/development/HANDOFF.md`,
`docs/development/progress.md` + `roadmap.md` + `docs/product/feature-matrix.md`,
and the matching `.opencode/workflows/vetka-<milestone>.js` contract (file
ownership per implementer, cargo gate, review/doc responsibilities). Do the same
in every new prompt/skill: reference the path, state the one question, never
paste the source doc into the prompt.

## Reference, don't inline

- `@prompts/...` / `@../prompts/...` file references already resolve in the
  workflow graphs — use references, not bodies, in node content; graph
  imports resolve relative to the importing graph. Command scripts use
  repository-relative paths from the run checkout.
- Cross-reference other skills **by name only** (`vetka-rust-engineering`),
  never `@skills/.../SKILL.md` (force-loads and burns context before needed).
- Move heavy reference (>~100 lines: API lists, full script text, catalogs) to
  a sibling file and link it; keep SKILL.md under ~500 words.

## Fidelity & compaction (Fabro 0.254.0 facts)

- Graph default is `default_fidelity="compact"` — artifacts between stages are
  compacted, not full. Prefer `compact` for milestone churn; reserve `full`
  only when a node genuinely needs the prior stage's verbatim output (e.g. the
  Integrate node consuming the A/B/C implementers' file lists).
- The top-level graph imports the milestone phases at parse time. Discovery
  resolves the open milestone from HEAD and reads its scope document only.
- `fabro dump --output <DIR> <RUN>` exports `events.jsonl`+projections for
  offline inspection instead of pulling run history into the agent context.

## Skill description discipline (discovery optimization)

- SKILL.md `description` = **when to use only** (start "Use when...", third
  person, ≤500 chars, keywords agents grep: error strings, symptoms, file
  paths, commands). Never summarize the workflow in the description — an agent
  will follow the description and skip the body.
- Name letters/numbers/hyphens, verb-first (`vetka-release-gate` not
  `vetka-release-management`). Keep the `vetka-` prefix so repo skills don't
  collide with the global `~/.fabro/skills/` superpowers namespace.
- Put searchable terms early and often (paths, env vars, command names).

## Verification

- `wc -w .fabro/skills/*/SKILL.md` — each body under ~500 words; descriptions
  ≤ 500 chars and each starts with "Use when".
- No `@skills/.../SKILL.md` force-load syntax in any prompt/skill body.
- New prompts reference `.fabro/migration-state.md` / `docs/development/*` /
  `.opencode/workflows/vetka-*.js` paths rather than restating their contents.
- `fabro validate` on edited graphs still reports `Validation: OK` (referenced
  prompt/script paths resolve).
