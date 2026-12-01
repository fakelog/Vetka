"""Offline recovery smoke tests with real processes, Git, and Fabro-format command logs."""
import io
import json
import os
import signal
import subprocess
import sys
import tempfile
import unittest
import urllib.error
from pathlib import Path
from unittest.mock import patch

sys.dont_write_bytecode = True
import render
import route

HERE = Path(__file__).resolve().parent
RUN = "01M8PGS9C0N1BYZRQSY45Q5ZYM"
MISMATCH = "Function calls count does not match function results count"


class Recovery(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.repo = self.root / "repo"
        self.runtime = self.root / "scratch" / ("date-" + RUN) / "runtime"
        subprocess.run(["git", "init", "-q", str(self.repo)], check=True)
        self.git("config", "user.name", "Smoke")
        self.git("config", "user.email", "smoke@example.invalid")
        (self.repo / "work").write_text("baseline\n")
        self.git("add", "work")
        self.git("commit", "-qm", "closed milestone")
        (self.repo / "work").write_text("staged\n")
        self.git("add", "work")
        (self.repo / "work").write_text("unfinished\n")
        (self.repo / "new").write_text("partial new file\n")
        self.head = self.git("rev-parse", "HEAD")
        self.status = self.git("status", "--porcelain")

    def git(self, *args):
        return subprocess.check_output(["git", *args], cwd=self.repo)

    def simulate(self, reason, attempt=1, config=None):
        stage = "m7.implement_a"
        source = stage if attempt == 1 else stage + f"_attempt{attempt}"
        target = stage + f"_recover{attempt}"
        output = self.runtime / "stages" / (target + "@0001") / "output.log"
        output.parent.mkdir(parents=True, exist_ok=True)
        events = [f'Sandbox initialized working_directory="{self.repo}" provider=local',
                  'Workflow run started', 'Run running', 'unused', 'unused',
                  f'Stage started node_id="{source}"', f'Stage failed node_id="{source}" error="{reason}" will_retry=false',
                  f'Stage started node_id="{target}"']
        (self.runtime / "server.log").write_text("".join(
            f"now INFO run{{id={RUN}}}: fabro_workflow::event::events: {event}\n" for event in events))
        env = dict(os.environ, FABRO_STORAGE_DIR=str(self.root), FABRO_CONFIG=str(config or self.root / "absent"))
        with output.open("w") as stream:
            proc = subprocess.run([sys.executable, HERE / "route.py", "implement_a", str(attempt)],
                                  cwd=self.repo, env=env, stdout=stream, stderr=subprocess.PIPE, timeout=12)
        self.assertEqual(self.git("rev-parse", "HEAD"), self.head)
        self.assertEqual(self.git("status", "--porcelain"), self.status)
        self.assertEqual((self.repo / "new").read_text(), "partial new file\n")
        return proc.returncode, output.read_text()

    def test_api_failure(self):
        error = urllib.error.HTTPError("http://mock", 503, "service unavailable", {}, io.BytesIO())
        with error:
            code, output = self.simulate(str(error))
        self.assertEqual(code, 0)
        self.assertIn("class=infra", output)

    def test_protocol_handoff(self):
        code, output = self.simulate(MISMATCH)
        self.assertEqual(code, 0)
        self.assertIn("class=protocol", output)
        snapshot, = (self.repo / ".git/vetka-recovery" / RUN).iterdir()
        self.assertIn("+unfinished", (snapshot / "changes.patch").read_text())
        self.assertIn("?? new", (snapshot / "status").read_text())

    def test_crashed_agent(self):
        child = subprocess.run([sys.executable, "-c", "import os, signal; os.kill(os.getpid(), signal.SIGKILL)"])
        self.assertEqual(child.returncode, -signal.SIGKILL)
        self.assertIn("class=agent", self.simulate(f"agent process exited with signal {-child.returncode}")[1])

    def test_fail_closed(self):
        for error, kind in [("could not compile Vetka", "source"), ("Unauthorized", "blocked"),
                            ("some other failure", "unknown")]:
            code, output = self.simulate(error)
            self.assertNotEqual(code, 0)
            self.assertIn("class=" + kind, output)

    def test_fallback_unavailable(self):
        self.assertNotEqual(self.simulate(MISMATCH, attempt=3)[0], 0)

    def test_parallel_api(self):
        settings = self.root / "settings.toml"
        settings.write_text('[llm.providers.litellm]\nbase_url="http://fixture/v1"')
        for scenario in ("ok", "duplicate", "swapped", "wrong-deployment", "http400"):
            calls = []
            def fake_http(req, timeout):
                msg = json.loads(req.data)
                calls.append(msg)
                self.assertEqual(msg["model"], route.MODEL[1])
                if scenario == "http400":
                    with urllib.error.HTTPError(req.full_url, 400, MISMATCH, {}, io.BytesIO()) as error:
                        raise error
                if len(calls) == 1:
                    message = dict(role="assistant", content=None, tool_calls=[
                        dict(type="function", id="L" if scenario == "duplicate" else call_id,
                             function=dict(name=name, arguments="{}"))
                        for call_id, name in [("L", "left_value"), ("R", "right_value")]])
                else:
                    right, left = msg["messages"][-2:]
                    self.assertEqual([right["tool_call_id"], left["tool_call_id"]], ["R", "L"])
                    values = [left["content"], right["content"]]
                    if scenario == "swapped":
                        values.reverse()
                    message = dict(role="assistant", content=",".join(values))
                result = io.BytesIO(json.dumps(dict(choices=[dict(message=message)])).encode())
                result.headers = {"x-litellm-model-id": "foreign" if scenario == "wrong-deployment" else msg["model"]}
                return result
            with patch.dict(os.environ, FABRO_CONFIG=str(settings)), patch("urllib.request.urlopen", fake_http):
                if scenario == "ok":
                    route.probe(route.MODEL[1])
                    self.assertEqual(len(calls), 2)
                else:
                    with self.assertRaises((ValueError, urllib.error.HTTPError)):
                        route.probe(route.MODEL[1])

    def test_graph(self):
        for stem in ("milestone", "production"):
            source = (HERE / (stem + ".template")).read_text()
            graph = render.expand(source)
            for stage, _, prompt, _ in render.AGENT.findall(source):
                for i in range(1, 5):
                    node = stage if i == 1 else f"{stage}_attempt{i}"
                    decl, = [line for line in graph.splitlines() if line.startswith(f"    {node} [")]
                    self.assertIn(f'prompt="{prompt}"', decl)
                    self.assertIn('fidelity="compact"', decl)
                    for edge in source.splitlines():
                        if edge.startswith(f"    {stage} ->"):
                            self.assertIn(edge.replace(stage + " ->", node + " ->", 1), graph)
                    if i < 4:
                        self.assertIn(f'{node} -> {stage}_recover{i} [condition="outcome=failed"]', graph)
                    else:
                        self.assertNotIn(f"{node} -> {stage}_recover", graph)


if __name__ == "__main__":
    unittest.main(verbosity=2)
