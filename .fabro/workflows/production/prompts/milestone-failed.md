A milestone child workflow (m5_launch.md / m6_launch.md / m7_launch.md /
m8_launch.md / m9_launch.md) or the cross-milestone review did NOT reach a
succeeded outcome.

Do NOT fabricate a pass. Do not modify application source. Do not re-run the
whole pipeline.

1. Capture the failing evidence from the run context (the child workflow's
   final outcome + the Integrate/Cargo gate command output).
2. Report honestly: which milestone, which gate (cargo test / cargo fmt /
   cargo check warning count vs 27 / independent Review), and the concrete
   failure lines.
3. State whether the failure is recoverable by the milestone's own bounded
   repair loop (Integrate Repair / Review Defect Repair / Cargo Gate Repair)
   or whether it needs a new pipeline run.

Use English; report user-facing notes in Russian.
