The pipeline Preflight command node failed. Inspect the actual script output
(.fabro/workflows/production/scripts/preflight.sh) and fix only the blocking
issue: missing tool, nonexistent referenced path, or a git state that would
break milestone sequencing.

Do not regenerate the pipeline. Do not modify application source. Do not
execute the production workflow. After your fix, the Preflight node will be
re-run by the engine; report the concrete cause and the fix.

Use English; report user-facing notes in Russian.
