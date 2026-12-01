#!/usr/bin/env python3
"""
Evidence-based review-verdict classifier (autonomous + production).

Scans the independent-review output (direct file via argv or env REVIEW_LOG,
or the live Fabro review-stage output log bound by a nonce marker) and prints
exactly one of APPROVED / CHANGES_REQUIRED / ERROR, exiting 0 only for APPROVED.
Routing by exit code makes CHANGES_REQUIRED handling automatic and
deterministic: it never depends on the model emitting an exact prefix.

APPROVED is returned only for an explicit APPROVED prefix with NO strong
defect evidence. Phrases asserting the ABSENCE of a defect ("no defect",
"0 new warnings", "review clean", "fmt clean", ...) are scrubbed before the
evidence scan so they never produce a false CHANGES_REQUIRED. Anything
without an explicit APPROVED prefix fails closed toward the repair loop.
"""
import os, re, sys, time
from pathlib import Path
from secrets import token_hex

MARKER_PREFIX = "vetka-classify-review-"


def _clean_absence_claims(lower):
    return re.sub(r"\b(no|without|0|zero|none|absent|review clean) ?[^\n]{0,24}(defect|failure|error|new warning|warning identity)",
                  " ", lower)


def _strong_defect_evidence(text):
    lower = _clean_absence_claims(text.lower())
    return bool(re.search(
        r"changes[ _]?required|defect|file:\s*\S+\.(rs|md|toml|sh):|test result: failed|"
        r"test failures present|new warning|warning identity|could not compile|error\[e\d+\]|"
        r"\b(does not meet|not satisfied)\b|fmt --check exit 1|diff in ",
        lower))


def classify(text):
    if re.match(r"^\s*APPROVED[:\s]", text):
        return "CHANGES_REQUIRED" if _strong_defect_evidence(text) else "APPROVED"
    if re.match(r"^\s*CHANGES_REQUIRED[:\s]", text) or _strong_defect_evidence(text):
        return "CHANGES_REQUIRED"
    return "CHANGES_REQUIRED"


def _find_log(storage, marker, deadline):
    pattern = "scratch/*/runtime/stages/*review@*/output.log"
    while True:
        matches = [c for c in storage.glob(pattern) if marker in c.read_text(errors="replace")]
        if matches or time.monotonic() >= deadline:
            return matches[0] if matches else None
        time.sleep(0.1)


def main():
    explicit = os.environ.get("REVIEW_LOG") or (sys.argv[1] if len(sys.argv) > 1 else None)
    if explicit and explicit != "-":
        path = Path(explicit)
        if path.is_file():
            verdict = classify(path.read_text(errors="replace"))
            print(verdict)
            sys.exit(0 if verdict == "APPROVED" else 1)
    marker = MARKER_PREFIX + token_hex(8)
    print(marker, flush=True)
    storage = Path(os.environ.get("FABRO_STORAGE_DIR", Path.home() / ".fabro" / "storage"))
    deadline = time.monotonic() + 8
    log = _find_log(storage, marker, deadline)
    if log is None:
        print("CHANGES_REQUIRED"); sys.exit(1)
    verdict = classify(log.read_text(errors="replace"))
    print(verdict)
    sys.exit(0 if verdict == "APPROVED" else 1)


if __name__ == "__main__":
    main()
