"""Run the installed Fabro against a local streaming API fixture in disposable Git repos."""
import http.server
import json
import os
import re
import secrets
import shutil
import signal
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

sys.dont_write_bytecode = True
from render import PRIMARY, ROOT, expand

ROLE = "TEST_ROLE_VETKA"
ERROR = "Function calls count does not match function results count"


def smoke_graph():
    return expand('''digraph Test {
    start [shape=Mdiamond]
    exit [shape=Msquare]
    review [label="test", prompt="@task.md"]
    stop [shape=parallelogram, script="exit 1", retry_policy="none"]
    gate [shape=parallelogram, script="touch verified"]
    start -> review
    review -> stop
    review -> gate [condition="outcome=succeeded && context.last_response matches ^APPROVED:"]
    gate -> stop
    gate -> exit [condition="outcome=succeeded"]
}''')


class Endpoint(http.server.BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def do_POST(self):
        data = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        self.server.observed.append((self.path, data.get("model"), bool(data.get("stream"))))
        case = self.server.case
        model = data["model"]
        messages = data["messages"]
        if not data.get("stream"):
            if not data.get("tools"):
                msg = dict(role="assistant", content="OK")
                finish_reason = "stop"
            elif not any(m["role"] == "tool" for m in messages):
                finish_reason = "tool_calls"
                calls = [dict(id=name, type="function", function=dict(name=name, arguments="{}"))
                         for name in ("left_value", "right_value")]
                msg = dict(role="assistant", content=None, tool_calls=calls)
            else:
                finish_reason = "stop"
                values = {m["tool_call_id"]: m["content"] for m in messages if m["role"] == "tool"}
                msg = dict(role="assistant", content=values["left_value"] + "," + values["right_value"])
            self.send_response(200)
            self.send_header("x-litellm-model-id", model)
            self.send_header("Content-Type", "application/json")
            self.end_headers()
            self.wfile.write(json.dumps(dict(id="chatcmpl-test", object="chat.completion",
                                            created=1, model=model, choices=[
                                                dict(index=0, message=msg, finish_reason=finish_reason)
                                            ])).encode())
            return
        agent_request = case is not None and ROLE in json.dumps(messages)
        if agent_request:
            self.server.requests.append((model, [m["role"] for m in messages]))
        fail = agent_request and (
            case == "exhaust" or (case == "fallback" and model == PRIMARY) or
            (case == "protocol" and len(self.server.requests) == 1)
        )
        if fail:
            body = json.dumps(dict(error=dict(message=ERROR, type="invalid_request_error"))).encode()
            self.send_response(400)
            self.send_header("Content-Type", "application/json")
            self.end_headers()
            self.wfile.write(body)
            return
        self.send_response(200)
        self.send_header("Content-Type", "text/event-stream")
        self.send_header("x-litellm-model-id", model)
        self.end_headers()
        content = "APPROVED: smoke" if agent_request else "OK"
        for delta, reason in [(dict(role="assistant", content=content), None), ({}, "stop")]:
            chunk = dict(id="chatcmpl-test", model=model, object="chat.completion.chunk", created=1,
                         choices=[dict(index=0, delta=delta, finish_reason=reason)])
            self.wfile.write(("data: " + json.dumps(chunk) + "\n\n").encode())
        self.wfile.write(b"data: [DONE]\n\n")


def run():
    with tempfile.TemporaryDirectory() as temp, http.server.ThreadingHTTPServer(("127.0.0.1", 0), Endpoint) as api:
        base = Path(temp)
        api.case, api.requests, api.observed = None, [], []
        threading.Thread(target=api.serve_forever, daemon=True).start()
        home = base / "home"
        home.mkdir()
        (home / "environments").mkdir()
        (home / "environments/vetka-local.toml").write_text('provider = "local"\n')
        sock = str(base / "fabro.sock")
        env = dict(os.environ, FABRO_HOME=str(home), FABRO_STORAGE_DIR=str(home / "storage"), FABRO_SERVER=sock,
                   SESSION_SECRET=secrets.token_hex(32), FABRO_DEV_TOKEN="fabro_dev_" + secrets.token_hex(32),
                   LITELLM_API_KEY="fixture", FABRO_NO_UPGRADE_CHECK="true")
        path = home / "settings.toml"
        env.update(FABRO_CONFIG=str(path), NO_PROXY="localhost,127.0.0.1", no_proxy="localhost,127.0.0.1")
        path.write_text(f'''_version = 1
[server.auth]
methods = ["dev-token"]
[llm.providers.litellm]
enabled = true
base_url = "http://127.0.0.1:{api.server_port}/v1"
''' + (ROOT / "recovery/models.toml").read_text())
        def command(*args, **kwargs):
            return subprocess.run(args, env=env, check=True, timeout=180, **kwargs)
        with (base / "server.log").open("w") as log:
            proc = subprocess.Popen(["fabro", "server", "start", "--foreground", "--bind", sock,
                                     "--config", str(path), "--no-web"], env=env, stdout=log, stderr=log,
                                    start_new_session=True)
            try:
                for _ in range(100):
                    if Path(sock).exists() or proc.poll() is not None:
                        break
                    time.sleep(.1)
                if not Path(sock).exists():
                    raise RuntimeError("isolated Fabro server could not bind")
                command("fabro", "auth", "login", "--server", sock, "--dev-token", env["FABRO_DEV_TOKEN"],
                        stdout=subprocess.DEVNULL)
                # CLI authentication and provider authentication are separate.
                # Provision the disposable server's vault before it starts a worker.
                command("fabro", "provider", "login", "--server", sock, "--provider", "litellm",
                        "--api-key-stdin", input=b"fixture\n", stdout=subprocess.DEVNULL)
                for case, expected in [("protocol", 2), ("fallback", 4), ("exhaust", 4)]:
                    repo = base / case
                    command("git", "init", "-q", str(repo))
                    rel = Path(".fabro/workflows/production")
                    shutil.copytree(ROOT / "recovery", repo / rel / "recovery")
                    config = (ROOT / "workflow.toml").read_text().replace('name = "gigachat-708b"', f'name = "{PRIMARY}"')
                    (repo / rel / "workflow.toml").write_text(config)
                    graph = smoke_graph()
                    (repo / rel / "workflow.fabro").write_text(graph)
                    (repo / rel / "task.md").write_text(ROLE)
                    command("fabro", "validate", str(rel / "workflow.toml"), cwd=repo)
                    command("git", "add", ".", cwd=repo)
                    command("git", "-c", "user.name=Smoke", "-c", "user.email=smoke@invalid", "commit", "-qm", "base", cwd=repo)
                    api.case, api.requests, api.observed = case, [], []
                    result = subprocess.run(["fabro", "run", str(rel / "workflow.toml")], cwd=repo, env=env,
                                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=240)
                    models = [m for m, roles in api.requests]
                    if models != (["gigachat-aistudio"] * min(3, expected) + ["gigachat-cloudru"] * (expected == 4)):
                        output = result.stdout.decode(errors="replace")[-3500:]
                        errors = [line for line in (base / "server.log").read_text().splitlines()
                                  if re.search(r"ERROR|WARN|failed|refused", line, re.I)]
                        diagnostics = output + "\n" + "\n".join(errors[-5:])
                        diagnostics = diagnostics.replace(env["FABRO_DEV_TOKEN"], "[redacted]").replace(
                            env["SESSION_SECRET"], "[redacted]")
                        raise AssertionError(f"{case}: expected {expected} agent calls, got {models}; "
                                             f"HTTP requests={api.observed}; fabro exit={result.returncode}\n"
                                             + diagnostics)
                    logs = [p.read_text() for p in (home / "storage/scratch").glob("*/runtime/server.log")]
                    trace, = [s for s in logs if f'working_directory="{repo}"' in s]
                    if (trace.count("reused=false") != expected or
                        (repo / "verified").exists() != (case != "exhaust") or
                        ("Workflow run failed" in trace) != (case == "exhaust") or
                        (case != "exhaust" and result.returncode != 0)):
                        raise AssertionError(f"{case}: session/gate/terminal status mismatch")
                    print("PASS", case)
            finally:
                if proc.poll() is None:
                    os.killpg(proc.pid, signal.SIGTERM)
                    proc.wait(timeout=15)


if __name__ == "__main__":
    run()
