---
name: vetka-integration-testing
description: Use when writing or running tests in tests/ or cfg(test) paths: architecture_boundaries_test, full_ui_e2e_test, ui_foundation_test, catalog_view_test, directory_engine_test, fixtures/, FakeLdapTransport record/replay, VETKA_LDAP lab gating. Triggers on test, e2e, integration test, lab-gated, skip-not-fail, software renderer, architecture test.
---

# Vetka Integration Testing

The concrete test harness for Vetka. The general "write a failing test first"
discipline is `superpowers:test-driven-development` (not repeated here); this
skill is the repo's actual harness, gates, and doubles.

## Test inventory

- `tests/architecture_boundaries_test.rs` — the inward-layer rule
  (`architecture_layer_dependencies_stay_inward`). Walks `src/{layer}` Rust
  files, skips `tests.rs` files and everything after a trailing
  `#[cfg(test)]\nmod tests` boundary, and asserts forbidden imports per layer
  (see `vetka-rust-engineering` table). `LEGACY_UI_IMPORTS` lists the legacy
  `src/ui/*` files still allowed to import `domain` — shrinking this set is
  progress, growing it is a defect.
- `tests/full_ui_e2e_test.rs` — 5 real-controller scenarios over the software
  renderer (user create+properties lifecycle, OU create+delete-protection,
  password reset+unlock, FSMO transfer+DFL raise, find+object picker). Drives
  `*DialogController` traits, not mocks.
- `tests/ui_foundation_test.rs` — theme tokens (`silnar` palette) + layout
  metrics via `slint::slint! { #[edition="1.19"] }`.
- `tests/catalog_view_test.rs`, `tests/directory_engine_test.rs` — catalog
  rows + `DemoDirectory` read/write round-trips.
- `tests/fixtures/ui_foundation.slint` — shared Slint fixture.

## Software-renderer harness (no display)

There is no Wayland/X display in this environment, so UI truth comes from
instantiating `MainWindow` on `MinimalSoftwareWindow`/`RepaintBufferType`
with a manual `WindowAdapter` event pump (pointer/keyboard fed by code).
`cargo test` is the only UI proof — there is no window smoke test. Never
claim "UI works" from a real window here.

## Lab gating (skip, never fail)

Real-DC tests gate on `VETKA_LDAP_URL` (+ `VETKA_LDAP_BIND` when a bind is
required) and an isolated lab DC (never a corporate domain). Without the vars
they `eprintln!` a skip message and return early — they must never panic or
`Err` on the missing gate. The cargo gate counts **only real failures**; a
skipped test is never reported as passed. `src/app/verification.rs` and
`infra/ldap/mod.rs` show the canonical skip pattern.

## FakeLdapTransport record/replay

`cfg(test)` `FakeLdapTransport::requests: RefCell<Vec<(request_type, dn)>>` —
each write method records `(type, target DN)` and returns success. Empty-DN /
unescaped-filter-value rejections happen **before** any entry is appended,
which is exactly what the unit tests assert. Never add a real network call on
a `cfg(test)` path; assert against `requests`.

## Cargo gate (the objective check)

Run exactly (baseline = 27 warnings; `cargo-gate.sh` counts `^warning:` lines — do **not** add `RUSTFLAGS="-D warnings"`, it hides the count and breaks `cargo test`):

1. `cargo fmt --all -- --check` → exit 0.
2. `cargo check --workspace --locked --features ldap` → `^warning:` ≤ 27, exit 0.
3. `cargo test --workspace --locked --features ldap` → 0 failures; skipped
   shown as skipped.

`cargo-gate.sh` (`.fabro/workflows/production/scripts/`) automates this and
routes failure to the bounded `cargo-repair` agent, never to a silent
`#[allow]`.

## Verification

- `cargo test --workspace --locked --features ldap` reports 0 failures and any
  lab test as skipped (not passed, not failed).
- `tests/architecture_boundaries_test.rs` passes after any import change.
- A lab-gated test run without `VETKA_LDAP_URL` exits 0 with skip messages,
  no panic.
- `FakeLdapTransport` test paths assert on `requests`, never on the network.
