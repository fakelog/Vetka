Integrate the completed work for the active milestone. Determine its ID and
dependency with .fabro/workflows/production/scripts/capture-baseline.sh.
Use the matching scope and ownership records from Discovery and read AGENTS.md.

Review the actual Git diff against the dependency. Wire owned modules through
the existing application entry points and add only permitted port methods.
Ensure every implementer's work is present and preserves prior milestones.
Use cargo fmt --all to prepare the tree. The next command stage runs the
Cargo gate and compares warnings against the preserved baseline.

Do not create a gate-closure commit, change the gate or baseline, or modify
acceptance tests to hide defects. Report integration changes and gaps in
English. The independent reviewer will assess the integrated tree.
