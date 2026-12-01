#!/usr/bin/env bash
# Call-through to the canonical production milestone commit (single source of truth).
exec bash .fabro/workflows/production/scripts/commit-milestone.sh "$@"
