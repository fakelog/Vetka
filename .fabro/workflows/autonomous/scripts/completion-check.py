#!/usr/bin/env python3
# Thin call-through to the canonical completion-check (single source of truth:
# .fabro/workflows/production/scripts/completion-check.py). The autonomous
# workflow references this path in its milestone sub-graph; the logic lives in
# the canonical production copy so the two graphs can never drift.
import os
import subprocess
import sys
from pathlib import Path

CANON = Path(__file__).resolve().parents[2] / "production" / "scripts" / "completion-check.py"
if not CANON.is_file():
    sys.exit("completeness: canonical completion-check.py missing at " + str(CANON))
os.execvp(sys.executable, [sys.executable, str(CANON)] + sys.argv[1:])
