# Vetka offline development commands (tested by runtime dry-run, 2026-12-01)

## Start a run with a goal

bash .fabro/workflows/autonomous/scripts/launch.sh '<goal>'

equivalent directly:
  fabro run .fabro/workflows/autonomous/workflow.toml --goal '<goal>' \
      --environment vetka-local --provider litellm --no-upgrade-check

dry-run (without LLM):
  fabro run .fabro/workflows/autonomous/workflow.toml --dry-run --no-upgrade-check --goal '<goal>'

## Resumption of an interrupted Fabro launch (any stage, with evidence)
  python3 .fabro/workflows/production/recovery/route.py <stage> <attempt> # failure classification + snapshot
  python3 .fabro/workflows/production/recovery/resume.py --record <stage> <attempt>   # durable handoff
  fabro resume <RUN>

## Deterministic review verdict classifier
  python3 .fabro/workflows/production/scripts/classify-review.py "<review output file>"  # APPROVED/0 | CHANGES_REQUIRED/1

## Checking the completeness of tasks
  python3 .fabro/workflows/autonomous/scripts/completion-check.py <milestone> #0 = task cards closed
