# Vetka Fabro skills — inventory

Project-specific engineering skills for the Vetka M3→M9 Fabro pipeline
(`.fabro/skills/<name>/SKILL.md`). Flat namespace; loaded by agents when their
description matches the task. General process disciplines (TDD, debugging,
planning, code review, skill authoring) already live in the global
`~/.fabro/skills/` superpowers namespace and are **not** duplicated here — each
skill below is the Vetka-specific contract layer that the global skills point at.

| Skill | When to use (short) | Grounded in |
|---|---|---|
| `vetka-rust-engineering` | Any Rust change in this workspace | Cargo gate (fmt/≤27 warnings/0 test fails), layer table, dead-symbol hygiene |
| `vetka-slint-ui` | `.slint` UI or `src/ui/*` bindings | Slint 1.19 a11y feature, software-renderer e2e harness, file map, GUI-thread rule |
| `vetka-active-directory-ldap` | LDAP/AD provider, bind, RootDSE, lab gating | `infra/ldap`, `VETKA_LDAP_URL`/`_BIND`, FakeLdapTransport, no-Kerberos fact |
| `vetka-authentication` | Auth/session/bind/SSO/credential paths | `AuthKind` model, in-memory-only secrets, skip-not-fail gating |
| `vetka-acl-delegation` | SD/ACE/Effective Access/AdminSDHolder/delegation wizard | M5 domain model, refusal-surface rule, templates |
| `vetka-security-engineering` | Secrets/privileged writes/refusals/gating | inert-until-gated providers, warning-count cargo gate, never-silent refusal |
| `vetka-integration-testing` | `tests/` or cfg(test) harness work | architecture test, software-renderer e2e, lab skip-not-fail, record/replay |
| `vetka-ux-accessibility` | Any user-facing surface / a11y / state machines | `docs/ux-gaps.json` debt map, enum-not-int rule |
| `vetka-performance` | Hot paths / dispatch / Rc/RefCell / measurement | off-GUI dispatch contract, no-tokio fact, objective measures |
| `vetka-release-gate` | Closing a milestone gate / cargo-gate / Fabro pipeline | `cargo-gate.sh`, preflight/baseline scripts, milestone.fabro phases |
| `vetka-context-optimization` | Writing prompts/skills/workflow content | discovery-prompt reuse pattern, compact fidelity, no `@skills/` force-load |

All SKILL.md files: YAML frontmatter `name`+`description` (≤500 chars, starts
"Use when…", third person), hyphenated names matching their directory, no
bundled executable scripts. Descriptions carry triggers only — never a workflow
summary — so agents read the body.
