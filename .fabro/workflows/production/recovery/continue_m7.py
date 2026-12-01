"""Prepare, but never start, a linked continuation of the November M7 incident."""
import argparse
import hashlib
import json
import shutil
import sys
import re
import subprocess
import tempfile
from pathlib import Path

sys.dont_write_bytecode = True

from render import ROOT, expand
from route import classify

RUN = "01M8PGS9C0N1BYZRQSY45Q5ZYM"
M5 = "a10486de4f28e826e6c37bf15d1da072e44c9dc9"
M6 = "df9ca15cc73ccdc1a1734fa438b581ea50c20d23"
SCRIPT = ".fabro/workflows/production/scripts"


def git(*args):
    return subprocess.check_output(["git", *args], text=True).strip()


def discovery(events):
    checkpoint = None
    for line in events:
        event = json.loads(line)
        if event.get("run_id") != RUN:
            raise ValueError("foreign run in export")
        if event.get("event") == "checkpoint.completed":
            checkpoint = event
    if not checkpoint or checkpoint["node_id"] != "m7.stop":
        raise ValueError("expected terminal m7.stop checkpoint")
    props = checkpoint["properties"]
    outcomes = props["node_outcomes"]
    for milestone in ("m5", "m6"):
        for stage in ("cargo_gate", "review", "docs", "final_commit", "completed"):
            if outcomes[f"{milestone}.{stage}"]["status"] != "succeeded":
                raise ValueError(f"{milestone}.{stage} incomplete")
        if not props["context_values"][f"response.{milestone}.review"].startswith("APPROVED:"):
            raise ValueError("unapproved milestone")
    failed = outcomes["m7.implement_a"]
    if (failed["status"] != "failed" or classify(failed["failure"]["message"]) != "protocol"
            or props["node_visits"]["m7.implement_a"] != 1
            or outcomes["m7.discovery"]["status"] != "succeeded"):
        raise ValueError("unexpected recovery position")
    report = props["context_values"]["response.m7.discovery"]
    if M6 not in report or hashlib.sha256(report.encode()).hexdigest() != (
        "10e65e33b565dc4d70f6b55a0f2fbc7179d45e61bac1d64876212e7d4f62ac91"
    ):
        raise ValueError("M7 discovery does not reference the verified baseline")
    return report


def remove_nodes(graph, removed):
    lines = []
    for line in graph.splitlines(keepends=True):
        edge = re.match(r"    (\w+) -> (\w+)", line)
        node = re.match(r"    (\w+) \[", line)
        if edge and removed.intersection(edge.groups()) or node and node[1] in removed:
            continue
        lines.append(line)
    return "".join(lines)


def prepare(directory, report):
    # All generated files reside in Git metadata, outside commit-milestone.sh's git add -A.
    (directory / "discovery.md").write_text(report)
    for name in ("milestones", "prompts"):
        shutil.copytree(ROOT / name, directory / name)
    top = (ROOT / "recovery/production.template").read_text()
    top = remove_nodes(top, {"m5", "m6", "m5_adminsd", "m5_baseline", "m6_baseline"})
    top = top.replace("    start -> preflight", '    preflight -> m7_baseline [condition="outcome=succeeded"]\n    start -> preflight')
    top = expand(top).replace('script="bash ' + SCRIPT + '/preflight.sh"',
                              'script="bash ' + SCRIPT + '/preflight.sh --incident-m7"')
    top = top.replace('m7 [import="./milestones/milestone.fabro"]', 'm7 [import="./remaining-m7.fabro"]')
    (directory / "workflow.fabro").write_text(top)

    milestone = (ROOT / "milestones/milestone.fabro").read_text()
    removed = {"implement_a", "implement_a_recover1", "discovery"}
    removed.update(f"discovery_attempt{i}" for i in (2, 3, 4))
    removed.update(f"discovery_recover{i}" for i in (1, 2, 3))
    milestone = remove_nodes(milestone, removed)
    milestone = milestone.replace("    exit [", "    start -> implement_a_attempt2\n    exit [")
    for filename in set(re.findall('@../prompts/([a-z-]+.md)', milestone)):
        prompt = (ROOT / "prompts" / filename).read_text()
        # The provenance-checked discovery is data, never a template.
        if "{% endraw" in report or "{%- endraw" in report:
            raise ValueError("unexpected template delimiter in discovery")
        (directory / filename).write_text(prompt + "\nPrior completed M7 Discovery report:\n{% raw %}\n" + report + "\n{% endraw %}\n")
    (directory / "remaining-m7.fabro").write_text(milestone.replace("@../prompts/", "@"))
    (directory / "workflow.toml").write_text((ROOT / "workflow.toml").read_text())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--events", type=Path, help="events.jsonl from fabro dump")
    parser.add_argument("--output", type=Path, help="new private directory outside the worktree")
    args = parser.parse_args()
    root = Path(git("rev-parse", "--show-toplevel"))
    if root != ROOT.parents[2]:
        raise ValueError("run inside the Vetka checkout")
    for prior, later in [(M5, M6), (M6, "HEAD")]:
        subprocess.run(["git", "merge-base", "--is-ancestor", prior, later], check=True)
    subprocess.run(["bash", f"{SCRIPT}/capture-baseline.sh", "--expect-active", "m7"], check=True)
    with tempfile.TemporaryDirectory() as temp:
        events = args.events
        if not events:
            subprocess.run(["fabro", "dump", "--output", temp, RUN], check=True)
            events, = Path(temp).rglob("events.jsonl")
        with events.open() as stream:
            report = discovery(stream)
    if args.output:
        directory = args.output.resolve()
        if directory.is_relative_to(root):
            raise ValueError("use an output directory outside the checkout")
        directory.mkdir(mode=0o700)
    else:
        directory = Path(tempfile.mkdtemp(prefix="vetka-m7-", dir=git("rev-parse", "--absolute-git-dir")))
    prepare(directory, report)
    subprocess.run(["fabro", "validate", str(directory / "workflow.fabro")], check=True)
    print("Discovery SHA256", hashlib.sha256(report.encode()).hexdigest())
    print("Prepared", directory / "workflow.toml")


if __name__ == "__main__":
    main()
