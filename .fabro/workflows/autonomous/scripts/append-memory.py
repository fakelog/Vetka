#!/usr/bin/env python3
# Call-through to the canonical production script (single source of truth).
import os, sys
from pathlib import Path
CANON = Path(__file__).resolve().parents[2] / "production" / "scripts" / "append-memory.py"
if not CANON.is_file():
    sys.exit("completeness: canonical append-memory.py missing at " + str(CANON))
os.execvp(sys.executable, [sys.executable, str(CANON)] + sys.argv[1:])
