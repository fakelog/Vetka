# Vetka production workflow (Fabro 0.254.0, 497aaba)

The production graph imports one sequential milestone graph for each of M5–M9.
Both graphs are generated from the two DOT templates in `recovery/`. Edit those
templates and run `python3 .fabro/workflows/production/recovery/render.py`.
Preflight checks that the committed graphs match. New runs start with
`fabro run .fabro/workflows/production/workflow.toml` from the checkout root.

## Worker setup

Use the local worker and its actual storage root (default `~/.fabro/storage`,
or set `FABRO_STORAGE_DIR` on the worker). One production writer per checkout.
Merge the two model definitions in `recovery/models.toml` into the Fabro
server settings and reload the server before starting production. Both are the
existing GigaChat 708B deployments from the gateway config. Keep the primary
deployment ID and backup deployment ID distinct. The gateway must address each
deployment by ID without cross-deployment failover inside an HTTP request.
Use the worker's gateway URL and `LITELLM_API_KEY` for the compatibility probe
if the gateway requires authentication. The probe checks the deployment response
header on both calls and checks the IDs and contents of two tool results.
The optional `python3 .fabro/workflows/production/recovery/route.py --probe-primary`
command checks the primary deployment on the worker. The M7 launcher lets
Fabro handle primary API errors through the regular recovery edges.

## Error handling and verification

Every agent role uses up to three total primary sessions and one backup session.
The original prompt and success edges apply to every attempt. Each invocation
uses compact fidelity, which allocates a fresh session in this engine. Source
changes, the index and untracked files stay in the local checkout. The command
on a failed edge identifies its own run and visit using a random marker in
Fabro's streaming command log. It reads the terminal agent error, records
status, HEAD and a binary tracked diff under the Git directory, and returns a
status to the graph. The next agent reads the implementation and handoff before
editing. Full tool transcripts and credentials are excluded from the handoff.

Recognized transport, tool-protocol and agent process failures enter recovery.
Source/test failures and CHANGES_REQUIRED go through the existing Cargo and
independent review repair loops. Ambiguous failure evidence, unavailable
backup, exhausted attempts, and an invalid review verdict stop the graph.
The backup probe runs immediately before the backup session. Per-agent attempts
do not expand the original repair visit budget on the entry node. A crash of the
entire worker interrupts execution; in that case inspect the durable checkpoint
and resume an interrupted run with Fabro after the worker is available again.

Run the offline process/Git suite and the live isolated worker fixture separately:

```bash
python3 .fabro/workflows/production/recovery/test_recovery.py
bash .fabro/workflows/production/scripts/test-gate-scenarios.sh
python3 .fabro/workflows/production/recovery/test_fabro_live.py
```

The live fixture needs permission to bind a loopback TCP port and Unix socket.
It uses dummy credentials, disposable Git repositories and temporary Fabro
storage. Successful offline fixtures alone do not verify worker orchestration.

## Continue run 01M8PGS9C0N1BYZRQSY45Q5ZYM

The recorded local checkout was the Vetka project directory. Its closure
commits are M5 a10486d and M6 df9ca15. The last successful agent checkpoint
is m7.discovery. The failed run retains the original compiled graph.

Once the live fixture passes on the host, commit the recovery changes separately
from the M7 implementation. Run this preparation command from that checkout:

```bash
python3 .fabro/workflows/production/recovery/continue_m7.py
```

The command exports the old run through Fabro, checks its terminal checkpoint,
review approvals and Git ancestry, and generates a TOML path under the Git
directory. It carries the full original M7 Discovery report into each remaining
M7 prompt and counts the failed agent as primary attempt one. From the same
checkout root, launch the printed TOML with
`fabro run --parent 01M8PGS9C0N1BYZRQSY45Q5ZYM <printed-workflow.toml>`.
Keep the workspace and old run intact. Verify the M7 baseline and the first
agent stage `m7.implement_a_attempt2` in the new event stream.
