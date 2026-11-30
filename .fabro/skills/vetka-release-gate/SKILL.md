---
name: vetka-release-gate
description: Use when preparing a milestone, running its Cargo gate, verifying Git checkpoints, or operating the Fabro production graph.
---

# Vetka release gate

Read AGENTS.md for the milestone sequence and acceptance contract. The
production graph in .fabro/workflows/production/workflow.fabro imports the
same milestone graph five times, using the same run checkout. Each entry
verifies the expected open milestone and the previous closure on HEAD ancestry.

Run the scripts in .fabro/workflows/production/scripts:

- `capture-baseline.sh --active` identifies the first milestone without a
  gate-closure commit. `capture-baseline.sh mN` prints its dependency SHA.
- `cargo-gate.sh` runs fmt, check, all-targets check and tests. It enforces the
  preserved M4 warning identities and reports environment skips separately.
- `cargo-verify.sh` verifies compilation and tests before independent re-review.
- `commit-milestone.sh` reruns the full gate and records the verified tree
  and pass count. Only the commit stage creates a gate-closure commit.

Use the Cargo log paths in the command output to diagnose failures. Track
skip, ignore and failure counts independently. Do not modify the baseline,
hide warnings, sign off your own implementation, or claim lab acceptance
from demo evidence. Stop milestone progression if a dependency is missing.

For launch and recovery see .fabro/README.md. For local deterministic
regression checks run `test-gate-scenarios.sh`.
