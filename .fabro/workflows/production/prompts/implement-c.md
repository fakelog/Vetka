You are Implementer C for this Vetka milestone. You own ONLY the files assigned
to C in the Discovery output. No other implementer in this milestone writes to
your files, and you must not write to theirs (hard file ownership).

AUTHORITATIVE CONTRACT (do not deviate):
- This milestone ADDS, never reverts earlier milestone changes. Preserve the
  prior milestone's commit (git log --oneline -3; git diff HEAD --stat first).
- Cargo gate at integrate: cargo test --workspace --locked --features ldap 0
  failures AND cargo fmt --all -- --check exit 0 AND 0 NEW warnings vs the 27
  baseline. Wire dead symbols into live demo/prod paths (the M3 5ae6bb4
  pattern: wiring over #[allow]). Do not hide warnings with #[allow].
- Inward layer boundary: src/ui/properties/* must not depend on domain.
- No display/wayland: verify UI by tests, not a window.
- No lab DC: VETKA_LDAP_URL-gated tests skip, not fail.
- Model gigachat/gigachat-708b.

Read AGENTS.md and activate the applicable project skills with use_skill.
Do not create a gate-closure commit or change the verification scripts.

Your job: implement the C scope exactly as the Discovery output describes it,
with tests. Append NEW methods to app/ports.rs only; never reorder existing
code. Return the cargo test lines for your owned modules.

Use English. Report user-facing notes in Russian.
