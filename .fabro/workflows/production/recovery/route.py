"""Failure edge for the local Fabro 0.254.0 worker. Unknown evidence stops the graph."""
import json
import os
import re
import subprocess
import sys
import tempfile
import time
import tomllib
import urllib.error
import urllib.request
from pathlib import Path
from secrets import token_hex

HOME = Path(os.environ.get("FABRO_HOME", Path.home() / ".fabro"))
MODEL = ("gigachat-aistudio", "gigachat-cloudru")
EVENT = re.compile(r'^\S+ +(INFO|ERROR|WARN) run\{id=([A-Z0-9]{26})\}: fabro_workflow::event::events: (.*)')
NODE = re.compile(r'Stage (started|completed|failed) node_id="([^"]+)"')


def classify(reason):
    # Source defects reported by Cargo and review have their own repair paths.
    rules = [
        ("protocol", r"function calls count does not match function results count|tool_call_id|tool calls?.{0,80}(missing|result count|must be followed)|orphan(ed)? tool result"),
        ("blocked", r"unauthorized|forbidden|invalid api key|authentication failed|permission denied|cancelled|canceled|context length|content.filter"),
        ("source", r"compilation.loop|test result: failed|error\[e\d+\]|could not compile|changes_required:"),
        ("infra", r"rate.limit|too many requests|\b(408|429|500|502|503|504)\b|timed? ?out|connection (reset|refused)|service unavailable|transport error|unexpected eof"),
        ("agent", r"agent (crashed|exited|terminated|panicked)|worker panicked|broken pipe|process exited (with signal|unexpectedly)|agent process.*signal"),
    ]
    return next((kind for kind, pattern in rules if re.search(pattern, reason.lower())), "unknown")


def failure(log, checkout, stage, attempt):
    # Parse worker events only. Tool stdout and model text are never replayed.
    expected = f"{stage}_recover{attempt}"
    source = stage if attempt == 1 else f"{stage}_attempt{attempt}"
    with log.open(errors="replace") as stream:
        correct_checkout = False
        active = failed = reason = None
        for line in stream:
            event = EVENT.match(line)
            if not event or not log.parents[1].name.endswith("-" + event[2]):
                continue
            body = event[3]
            if body.startswith("Sandbox initialized "):
                correct_checkout = f'working_directory="{checkout}" provider=local' in body
            if body.startswith("Workflow run "):
                active = failed = reason = None
            match = NODE.match(body)
            if not match:
                continue
            node = match[2]
            if match[1] == "started":
                active = node
            elif match[1] == "completed":
                active = failed = reason = None
            elif match[1] == "failed":
                active, failed = None, node
                reason = body.partition(' error="')[2].rpartition('" will_retry=false')[0]
        if correct_checkout and active and active.split(".")[-1] == expected:
            prefix = active.removesuffix(expected)
            if failed == prefix + source and reason:
                return classify(reason)
            return "unknown"
    return None


def probe_key(endpoint):
    key = os.environ.get("LITELLM_API_KEY")
    if key:
        return key
    # The local Compose gateway authenticates probes with its existing key.
    # Read just that setting, without executing the dotenv file.
    if endpoint.rstrip("/") == "http://127.0.0.1:4000/v1":
        dotenv = Path.home() / "Services/litellm/.env"
        if dotenv.is_file():
            for line in dotenv.read_text().splitlines():
                name, separator, value = line.partition("=")
                if separator and name.strip() == "LITELLM_MASTER_KEY":
                    value = value.strip()
                    if len(value) >= 2 and value[0] in ("'", '"') and value[-1] == value[0]:
                        value = value[1:-1]
                    if value:
                        return value
    return ""


def completion(endpoint, key, model, messages, tools):
    payload = dict(model=model, messages=messages, tools=tools, stream=False)
    headers = {"Content-Type": "application/json"}
    request = urllib.request.Request(endpoint.rstrip("/") + "/chat/completions",
                                     json.dumps(payload).encode(), headers=headers)
    if key:
        request.add_unredirected_header("Authorization", "Bearer " + key)
    with urllib.request.urlopen(request, timeout=45) as response:
        if response.headers.get("x-litellm-model-id") != model:
            raise ValueError("unverified deployment")
        choice = json.load(response)["choices"][0]
        return choice["message"]


def probe(model, request=completion):
    settings = Path(os.environ.get("FABRO_CONFIG", HOME / "settings.toml"))
    provider = tomllib.loads(settings.read_text())["llm"]["providers"]["litellm"]
    endpoint = provider["base_url"]
    key = probe_key(endpoint)
    tools = [dict(type="function", function=dict(name=name, description="Read the probe value",
             parameters=dict(type="object", properties={}))) for name in ("left_value", "right_value")]
    messages = [dict(role="user", content="Call left_value and right_value together. "
                     "Then reply with their values in left,right order, separated only by a comma.")]
    reply = request(endpoint, key, model, messages, tools)
    calls = reply["tool_calls"]
    if (reply["role"] != "assistant" or len(calls) != 2 or
        {c["function"]["name"] for c in calls} != {"left_value", "right_value"} or
        any(not isinstance(c["id"], str) or not c["id"] or c["type"] != "function" or
            json.loads(c["function"]["arguments"]) != {} for c in calls) or calls[0]["id"] == calls[1]["id"]):
        raise ValueError("invalid parallel tool calls")
    messages.append({k: reply[k] for k in ("role", "content", "tool_calls") if k in reply})
    values = {name: token_hex(4) for name in ("left_value", "right_value")}
    for call in reversed(calls):
        messages.append(dict(role="tool", tool_call_id=call["id"], content=values[call["function"]["name"]]))
    final = request(endpoint, key, model, messages, tools)
    if final.get("tool_calls") or final["content"].strip() != ",".join(values.values()):
        raise ValueError("incorrect tool-result association")


def main():
    if sys.argv[1:] == ["--check-models"]:
        settings = Path(os.environ.get("FABRO_CONFIG", HOME / "settings.toml"))
        models = tomllib.loads(settings.read_text())["llm"]["models"]
        primary = models.get(MODEL[0], {})
        if primary.get("api_id") != MODEL[0] or primary.get("provider") != "litellm":
            raise ValueError("primary deployment is not registered")
        return
    if sys.argv[1:] == ["--probe-primary"]:
        probe(MODEL[0])
        return
    stage, number = sys.argv[1:]
    attempt = int(number)
    if attempt not in (1, 2, 3):
        raise ValueError("invalid attempt")
    checkout = subprocess.check_output(["git", "rev-parse", "--show-toplevel"], text=True).strip()
    storage = Path(os.environ.get("FABRO_STORAGE_DIR", HOME / "storage"))
    if not re.fullmatch(r"[a-z][a-z0-9_]*", stage):
        raise ValueError("invalid stage")
    # Fabro streams this process's stdout to the visit-specific output.log.
    # A nonce binds this classifier to its own run even across concurrent runs.
    marker = "vetka-recovery-" + token_hex(16)
    print(marker, flush=True)
    pattern = f"scratch/*/runtime/stages/*{stage}_recover{attempt}@*/output.log"
    deadline = time.monotonic() + 8
    while True:
        matches = []
        for output in storage.glob(pattern):
            with output.open("rb") as stream:
                if marker.encode() in stream.read(1024).splitlines():
                    matches.append(output)
        if matches or time.monotonic() >= deadline:
            break
        time.sleep(0.1)
    if len(matches) != 1:
        raise ValueError("no unique active stage")
    log = matches[0].parents[2] / "server.log"
    kind = failure(log, checkout, stage, attempt)
    print(f"[recovery] {stage} attempt={attempt} class={kind}", flush=True)
    if kind not in {"protocol", "agent", "infra"}:
        raise SystemExit(1)
    run_id = log.parents[1].name.split("-")[-1]
    git_dir = Path(subprocess.check_output(["git", "rev-parse", "--absolute-git-dir"], text=True).strip())
    directory = git_dir / "vetka-recovery" / run_id
    directory.mkdir(mode=0o700, parents=True, exist_ok=True)
    snapshot = Path(tempfile.mkdtemp(prefix=f"{stage}-{attempt}-", dir=directory))
    for filename, args in [("head", ["rev-parse", "HEAD"]),
                           ("status", ["status", "--short", "--untracked-files=all"]),
                           ("changes.patch", ["diff", "--no-ext-diff", "--binary", "HEAD"])]:
        with (snapshot / filename).open("wb") as target:
            subprocess.run(["git", *args], stdout=target, check=True)
    print(f"[recovery] handoff={snapshot}", flush=True)
    if attempt == 3:
        settings = Path(os.environ.get("FABRO_CONFIG", HOME / "settings.toml"))
        backup = tomllib.loads(settings.read_text())["llm"]["models"].get(MODEL[1], {})
        if backup.get("api_id") != MODEL[1] or backup.get("provider") != "litellm":
            raise ValueError("backup deployment is not registered")
        probe(MODEL[1])


if __name__ == "__main__":
    try:
        main()
    except urllib.error.HTTPError as exc:
        sys.exit(f"[recovery] LiteLLM probe returned HTTP {exc.code}")
    except (OSError, KeyError, ValueError, IndexError, TypeError) as exc:
        # Never print provider responses, URLs containing credentials or messages.
        sys.exit(f"[recovery] insufficient evidence or deployment unavailable ({type(exc).__name__})")
