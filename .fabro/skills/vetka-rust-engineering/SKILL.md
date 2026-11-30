---
name: vetka-rust-engineering
description: Use when writing, editing, or reviewing Rust in the Vetka workspace (crates/vetka + crates/error_handler). Triggers on cargo, Cargo.toml, src/, layer architecture, warnings, fmt, the cargo gate, or any Rust change to this repo. Not for general Rust outside this project.
---

# Vetka Rust Engineering

Project-specific Rust conventions for the Vetka AD management console. This is
the repo's concrete contract layer; the general TDD discipline lives in
superpowers:test-driven-development and is not repeated here.

## Workspace shape

- Single binary `vetka` (`Cargo.toml` workspace, resolver 3). Only workspace
  member besides the app is `crates/error_handler` (currently unused — do not
  add new members without need).
- `edition = "2024"`, `rust-version = "1.100"` (toolchain is 1.100.0; no
  `rust-toolchain` file — do not assume nightly or a pinned toolchain file).
- `slint` is pinned `=1.19.0` with `default-features=false` and features
  `std`, `backend-winit`, `renderer-software`, `compat-1-2`, `accessibility`.
  `ldap3` is **optional**, gated behind the `ldap` Cargo feature. There is no
  tokio/thiserror anywhere; the app is single-threaded by design.
- Build: `slint-build::compile("ui/main_window.slint")` in `build.rs`.

## Layer architecture (enforced, not advisory)

Inward-only rule asserted by `tests/architecture_boundaries_test.rs::architecture_layer_dependencies_stay_inward`:

| Layer | May depend on | May NOT depend on |
|---|---|---|
| `domain` | (leaf) | app, infra, ui, directory, directory_contracts, bootstrap |
| `app` | domain | infra, ui, directory, directory_contracts, bootstrap |
| `infra` | domain, app | ui, directory, bootstrap |
| `ui` | app only | domain, infra |

`directory`/`directory_contracts` are cross-cutting facades forbidden below
`app`; `tests.rs` files are exempt. The open M5 violation
(`ui/properties/effective_access.rs` → `domain`) is fixed by routing through
`app`, never by adding another cross-layer import.

## Cargo gate (the release contract)

Run via `.fabro/workflows/production/scripts/cargo-gate.sh` (baseline = 27 warnings; warnings are counted against the baseline, not denied with `-D warnings`, which would hide the real `^warning:` count and break `cargo test` compilation):

1. `cargo fmt --all -- --check` → exit 0.
2. `cargo check --workspace --locked --features ldap` → `^warning:` count ≤ 27
   (0 new). Count `^warning:` lines across lib + targets, excluding the summary.
3. `cargo test --workspace --locked --features ldap` → 0 failures. Skipped
   (lab-gated) tests are never reported as passed.

`cargo check` errors fail the gate regardless of warning count; gate failures
route to the bounded `cargo-repair` agent, never to a silent `#[allow]`.

## Dead-symbol hygiene

New warnings are gate failures (baseline 27). The M5 fix cycle wires dead
symbols into live demo/prod paths rather than `#[allow(dead_code)]`. Re-derive
the dead set from a fresh `cargo check` — never trust a stale list. Milestone
owned files are NEW files only; later milestones **append** methods to
`src/app/ports.rs`, never reorder earlier code.

## Verification

- `cargo fmt --all -- --check` exit 0; `cargo check --workspace --locked --features ldap` `^warning:` ≤ 27 exit 0; `cargo test --workspace --locked --features ldap` 0 failures (skipped counted as skipped).
- `architecture_layer_dependencies_stay_inward` passes; no new cross-layer import in `src/{domain,app,infra,ui}`.
