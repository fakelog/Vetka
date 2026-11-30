#!/usr/bin/env bash
# Review repairs must compile and pass the tests before independent re-review.
set -euo pipefail
exec bash "$(dirname "$0")/cargo-gate.sh" verify
