# Vetka development progress

Durable snapshot of what is done and what is in flight. Update at each milestone.

## Product goal
**Full ADUC replacement** (`docs/product/requirements.md`), not a demo interface.
M0 is the first checkable stage and is complete; the current milestone is **M1**.

## M0 — Demo interface: DONE (2026-11-29)
- `cargo build --locked --bin vetka` GREEN → `/tmp/cargo-target/debug/vetka`.
- `cargo test --workspace --locked` 88 passed / 0 failed (5 e2e scenarios incl.
  write ops on the demo provider).
- Catalog tree, object list, property inspector, search, toolbar history,
  console-scenario engine wired through real UI controllers.
- **M0 exit does NOT satisfy the task.** Transition to M1 is automatic.

## M1 — Real LDAP/AD provider + auth + TLS: IN PROGRESS (not started in code)
- No real LDAP provider exists yet (only `src/infra/demo`).
- `src/app/ports.rs` already defines `DirectoryReadPort`/`DirectoryWritePort` —
  the real provider must implement these same traits.
- Next concrete code step: `src/infra/ldap/mod.rs` (or `vetka-ldap` crate) +
  RootDSE/naming-contexts/search + isolated-lab gated tests.

## Blockers
| # | Blocker | Impact | Status |
|---|---------|--------|--------|
| 1 | No display/wayland in this session | Can't launch the Slint window for visual check | Open — recorded, not a stop for M1 (88 UI-controller tests are the verifiable proxy). Re-test in `xvfb`-equipped env when available. |
| 2 | No lab DC in this environment | M1 real-provider acceptance can't be evidenced here | Open — M1 code + demo-provider tests proceed; lab-gated tests are **skipped** (not failed) when `VETKA_LDAP_URL` absent. Never point at a corporate domain. |
| 3 | `cargo fmt --check` pre-existing style diffs | Cosmetic only | Not a blocker (AGENTS.md). New M1 code must not add warnings. |
| 4 | Flatpak clang linker (prior memory) | — | **Does NOT apply** in this env. |

## Next actions (no user confirmation needed between milestones)
1. Implement `src/infra/ldap/mod.rs` real provider behind existing ports; keep
   `DemoDirectory` as offline test double.
2. Add auth session (SSO/UPN/`DOMAIN\user`, no stored password, logout clears).
3. Add isolated-lab gated integration tests (`VETKA_LDAP_URL`/`VETKA_LDAP_BIND`).
4. Verify M1 exit; independent review of the diff; update this file + feature-matrix.
5. Proceed to M2 (GC + saved-queries XML round-trip) automatically.
