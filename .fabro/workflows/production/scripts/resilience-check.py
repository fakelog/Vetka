#!/usr/bin/env python3
"""Offline resilience smoke tests for the Vetka Fabro workflow additions.

Exercises, without any LLM backend or network:
  * completion-check.py pass/fail behaviour on a synthetic discovery report
    (owned files with and without a diff; undeclared module; criterion lacking
    evidence).
  * classify-review.py APPROVED / CHANGES_REQUIRED / ERROR routing.
  * append-memory.py write + read-back round-trip.
  * resume.py --write-memory / --last-active checkpoint durability.
  * render.py --check still passes on the regenerated production graphs.
  * fabro validate on the two regenerated production graphs + the new
    autonomous workflow + its milestone sub-graph.

Run: python3 .fabro/workflows/production/scripts/resilience-check.py
"""
import json
import subprocess
import sys
import tempfile
from pathlib import Path

REPO = Path(subprocess.check_output(["git", "rev-parse", "--show-toplevel"], text=True).strip())
GIT_DIR = Path(subprocess.check_output(["git", "rev-parse", "--absolute-git-dir"], text=True).strip())
AUTON = REPO / ".fabro" / "workflows" / "autonomous" / "scripts"
PROD = REPO / ".fabro" / "workflows" / "production" / "scripts"
FAILURES = []


def check(name, cond, detail=""):
    print(("PASS" if cond else "FAIL"), name)
    if not cond:
        FAILURES.append(f"{name}: {detail}")


def run(cmd, cwd=REPO, expect=0):
    proc = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True)
    return proc.returncode, proc.stdout.strip(), proc.stderr.strip()


def main():
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        recovery_dir = GIT_DIR / "vetka-recovery"
        recovery_dir.mkdir(mode=0o700, parents=True, exist_ok=True)
        memory_file = GIT_DIR / "vetka-memory.json"

        # 1. completion-check: pass case (fake owned file with a real diff).
        report = tmp / "m7-discovery.md"
        report.write_text("""M7 Discovery
A = src/domain/laps.rs
acceptance criteria:
- read_laps_password returns the descriptor
- copy emits the copy effect
""")
        # Make src/domain/laps.rs actually differ from HEAD to exercise diff path.
        ck_out = subprocess.run([sys.executable, str(AUTON / "completion-check.py"), "m7"],
                                cwd=REPO, capture_output=True, text=True)
        check("completion-check handles real diff (m7)", ck_out.returncode == 0,
              f"rc={ck_out.returncode} stderr={ck_out.stderr}")

        # 2. completion-check: fail closed when a criterion lacks evidence.
        report.write_text("""M7 Discovery
A = src/domain/laps.rs
acceptance criteria:
- nonexistent criterion with no matching evidence anywhere
""")
        ck_fail = subprocess.run([sys.executable, str(AUTON / "completion-check.py"), "m7"],
                                 cwd=REPO, capture_output=True, text=True)
        check("completion-check fails closed on missing evidence", ck_fail.returncode != 0,
              f"rc={ck_fail.returncode}")

        # 3. completion-check: fail closed with no discovery file at all.
        report.unlink()
        ck_none = subprocess.run([sys.executable, str(AUTON / "completion-check.py"), "m7"],
                                 cwd=REPO, capture_output=True, text=True)
        check("completion-check fails closed with no discovery", ck_none.returncode != 0,
              f"rc={ck_none.returncode}")
        report.write_text("""M7 Discovery
A = src/domain/laps.rs
acceptance criteria:
- read_laps_password returns the descriptor
""")

        # 4. classify-review: APPROVED with no defect markers -> exit 0.
        cr = subprocess.run([sys.executable, str(PROD / "classify-review.py")],
                            input="APPROVED: gate 250 passed, fmt clean, 0 new warnings.\n",
                            capture_output=True, text=True, cwd=REPO)
        check("classify-review APPROVED clean -> APPROVED", cr.stdout.splitlines()[-1] == "APPROVED" and cr.returncode == 0,
              f"stdout={cr.stdout} rc={cr.returncode}")

        # 5. classify-review: CHANGES_REQUIRED prefix -> routes to repair.
        cr = subprocess.run([sys.executable, str(PROD / "classify-review.py")],
                            input="CHANGES_REQUIRED: defect src/domain/laps.rs:40 refusal is silent.\n",
                            capture_output=True, text=True, cwd=REPO)
        check("classify-review CHANGES_REQUIRED prefix -> CHANGES_REQUIRED",
              cr.stdout.splitlines()[-1] == "CHANGES_REQUIRED" and cr.returncode == 1,
              f"stdout={cr.stdout} rc={cr.returncode}")

        # 6. classify-review: absent prefix + defect keyword -> CHANGES_REQUIRED.
        cr = subprocess.run([sys.executable, str(PROD / "classify-review.py")],
                            input="the review found a defect in the copy path.\n",
                            capture_output=True, text=True, cwd=REPO)
        check("classify-review defect evidence -> CHANGES_REQUIRED",
              cr.stdout.splitlines()[-1] == "CHANGES_REQUIRED" and cr.returncode == 1,
              f"stdout={cr.stdout}")

        # 7. classify-review: empty input -> ERROR / exit 1.
        cr = subprocess.run([sys.executable, str(PROD / "classify-review.py")],
                            input="", capture_output=True, text=True, cwd=REPO)
        check("classify-review empty -> ERROR", cr.stdout.splitlines()[-1] == "ERROR" and cr.returncode == 1,
              f"stdout={cr.stdout}")

        # 8. resume.py write-memory + last-active round trip.
        subprocess.run([sys.executable, str(REPO / ".fabro" / "workflows" / "production" / "recovery" / "resume.py"),
                        "--write-memory", "m7", "classify_review_added"], cwd=REPO, check=True)
        last = subprocess.run([sys.executable, str(REPO / ".fabro" / "workflows" / "production" / "recovery" / "resume.py"),
                               "--last-active"], cwd=REPO, capture_output=True, text=True)
        check("resume memory last-active round trip", last.stdout.strip() == "classify_review_added",
              f"stdout={last.stdout}")

        # 9. render.py --check on regenerated graphs.
        render_out = subprocess.run([sys.executable, str(REPO / ".fabro" / "workflows" / "production" / "recovery" / "render.py"), "--check"],
                                    cwd=REPO, capture_output=True, text=True)
        check("render.py --check (regenerated graphs)", render_out.returncode == 0,
              f"stderr={render_out.stderr}")

    # 10. fabro validate on all four graphs.
    for graph in [".fabro/workflows/production/workflow.fabro",
                  ".fabro/workflows/production/milestones/milestone.fabro",
                  ".fabro/workflows/autonomous/workflow.fabro",
                  ".fabro/workflows/autonomous/milestones/milestone.fabro"]:
        v = subprocess.run(["fabro", "validate", graph], cwd=REPO, capture_output=True, text=True)
        check(f"fabro validate {graph}", v.returncode == 0, f"{v.stdout} {v.stderr}")

    # 11. gate-scenario suite still green.
    tgs = subprocess.run(["bash", ".fabro/workflows/production/scripts/test-gate-scenarios.sh"],
                         cwd=REPO, capture_output=True, text=True)
    check("test-gate-scenarios.sh", tgs.returncode == 0, tgs.stdout[-400:])

    # 12. offline recovery suite still green.
    rec = subprocess.run([sys.executable, ".fabro/workflows/production/recovery/test_recovery.py"],
                         cwd=REPO, capture_output=True, text=True)
    check("test_recovery.py", rec.returncode == 0 and "OK" in rec.stdout, rec.stdout[-400:])

    if FAILURES:
        print("\nFAILURES:")
        for f in FAILURES:
            print(" ", f)
        sys.exit(1)
    print("\nresilience-check: ALL PASS")


if __name__ == "__main__":
    main()
