Launch the M9 child workflow (milestones/milestone.fabro). M9 is the FINAL
stage; it runs ONLY after the M8 commit landed (verify on the tree first). M9
closes the overall M3->M9 Definition of Done.

Pass to the child context:
- milestone = M9
- prior_commit = the landed M8 commit (verify on the tree).
- owned files (NEW only): A = src/app/pilot.rs + src/app/operations/pilot_ops.rs
  (pilot observation recorder + delegated-ops executor scoped to pilot OUs +
  wider-rollout emitter; a delegated op outside a pilot OU is refused and names
  the OU; rollout only after the 10-working-day clock); B =
  src/app/rsat_fallback.rs + src/app/pilot_clock.rs + src/app/t24.rs (every
  RSAT fallback logged with reason; >=10-working-day pilot clock with weekends
  excluded and a stub override; signed T24 record with a demo-path signature
  marker, no real key); C = src/app/daily_tasks.rs + src/app/walkthroughs.rs
  (approved daily-task set with a 'done in Vetka' tracker; mandatory ADUC
  walkthrough registry with a zero-open assertion for the claimed profile — 0
  for fully-covered, non-zero otherwise).
- cargo gate: cargo test --workspace --locked --features ldap 0 failures;
  cargo fmt --all -- --check exit 0; 0 new warnings vs 27.
- Append NEW methods to app/ports.rs only; never reorder M4-M8 code.
- Docs node: progress.md M9 DONE + feature-matrix M9 rows + roadmap M9 line
  (final stage); handoff 'M9 = final stage; product at Definition of Done'.

Do NOT modify application source yourself. Do NOT run the cargo gate yourself.
Use English; report user-facing notes in Russian.
