#!/usr/bin/env bash
# Host entry point for the verified M7 continuation of the November incident.
set -euo pipefail
cd "$(dirname "$0")/../../../.."
p=.fabro/workflows/production
run=01M8PGS9C0N1BYZRQSY45Q5ZYM
bash "$p/scripts/capture-baseline.sh" --expect-active m7
python3 "$p/recovery/render.py" --check
python3 "$p/recovery/test_recovery.py"
bash "$p/scripts/test-gate-scenarios.sh"
python3 "$p/recovery/test_fabro_live.py"

python3 - "$p/recovery/models.toml" <<'PY'
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time
import tomllib
from pathlib import Path

path = Path(os.environ.get("FABRO_CONFIG", Path(os.environ.get("FABRO_HOME", Path.home() / ".fabro")) / "settings.toml"))
old = path.read_text()
models = tomllib.loads(old)["llm"]["models"]
fragment = Path(sys.argv[1]).read_text()
wanted = tomllib.loads(fragment)["llm"]["models"]
missing = wanted.keys() - models.keys()
for name in wanted.keys() & models.keys():
    if any(models[name].get(k) != wanted[name][k] for k in ("api_id", "provider")):
        sys.exit(f"Conflicting deployment settings for {name}")
if missing:
    sections = re.split(r"(?=^\[llm\.models\.)", fragment, flags=re.M)
    extra = "".join(s for s in sections if any(s.startswith(("[llm.models." + n + "]", "[llm.models." + n + ".")) for n in missing))
    new = old.rstrip() + "\n\n" + extra
    tomllib.loads(new)
    shutil.copy2(path, path.with_name("settings.toml.bak-" + str(time.time_ns())))
    with tempfile.NamedTemporaryFile(mode="w", dir=path.parent, delete=False) as f:
        f.write(new)
    os.replace(f.name, path)
    subprocess.run(["fabro", "server", "restart"], check=True)
PY
python3 "$p/recovery/route.py" --check-models
if [[ -n "$(git status --porcelain -- AGENTS.md "$p")" ]]; then
    git add -- AGENTS.md "$p"
    git commit --only -m "build: add bounded recovery for Fabro agent stages" -- AGENTS.md "$p"
fi
dest="$(mktemp -d)/m7"
printf '[m7] Exporting the discovery checkpoint from run %s\n' "$run"
python3 "$p/recovery/continue_m7.py" --output "$dest"
exec fabro run "$dest/workflow.toml" --provider litellm --environment vetka-local --parent "$run"
