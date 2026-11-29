# Vetka development blockers

Hard blockers for Release 1 ("Demo interface") and their status.

| # | Blocker | Impact | Status |
|---|---------|--------|--------|
| 1 | Prior memory: cargo check/test fail — clang linker not found (os error 2) inside Flatpak | Builds/tests can't run | **Does NOT apply in this environment** — `cargo build --locked` succeeds here. Kept for awareness only. |
| 2 | `cargo fmt --check` pre-existing style diffs across many files | Cosmetic only | Not a release blocker (AGENTS.md: don't reformat working code). |
| 3 | App launch / real scenario walk not yet smoke-tested in this env | Acceptance criterion unverified | Open — run `cargo run --locked --bin vetka -- --demo` and a spec scenario walkthrough. |

No hard blocker currently prevents Release 1 code work.
