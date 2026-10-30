# Commands and checks actually executed

2026-10-23 UTC. This is metadata/research/document evidence, not a runtime test
suite. Commands used the repository cwd unless `/tmp`/temporary cwd is stated.
Root is the sole repository writer; research/review children were read-only.

## Repository and package baseline

```sh
pwd
git status --short --branch
git rev-parse HEAD
git remote -v
python3 agent-workspace-plan/tools/check_plan.py
```

Initial result: `main...origin/main`, only `?? agent-workspace-plan/`, HEAD
`9e76bc4b91138629a138a27145139417a91bf621`, origin
`https://github.com/zainzafar90/zenro.git`. `git ls-files` established only the
README and .gitignore were previously tracked. Plan checker exited 0:

```text
PLAN CHECK PASSED: 30 requirements, 53 acceptance scenarios, 25 tickets, 3 native adapters.
Dependency graph is acyclic; cross-references and required files are valid.
This is plan validation only. No application or live-provider tests are claimed.
```

A Python stdlib heredoc loaded `MANIFEST.json`; for each of 30 entries it asserted
byte count and `hashlib.sha256(Path(...).read_bytes()).hexdigest()`, and counted
31 imported files. All assertions passed before edits. The unchanged package
was committed locally:

```sh
git switch -c chore/baseline-m0-01
git add -- agent-workspace-plan
git commit -m "docs: preserve imported Markhor engineering plan baseline"
```

Initial sandbox branch creation could not create `.git/refs/heads/chore/...` and
exited 128 before staging/commit. Authorized local Git escalation then succeeded:
`004c10f`, 31 files / 3439 insertions. No push. Root discovery/name/readback was
checked with the plan checker and `git diff --check` (both exit 0), then committed
as `8f7a031` with message `docs: connect root instructions and select Markhor repository`.

Instruction reads used `cat`, `rg --files`, selected JSON reads in Python and
`sed`. Parent `/Users/zainzafar/AGENTS.md`, package instructions, handoffs, all
docs/state, M0-01 and exact T01/T50/T51 were read. Relevant local research,
verification-before-completion and plan-execution skills were read; existing
plan and one-writer constraint governed this bounded work. Exploratory scans
had missing-path / zsh-special-variable failures, then were corrected.

## Local native inventory

Python `shutil.which` and `subprocess.run(..., cwd='/tmp', timeout=20,
capture_output=True)` executed the version commands in
[local-inventory.md](local-inventory.md). No prompt arguments were supplied.
`ls -l` resolved executable links. `Path.resolve`, `stat` and
`hashlib.file_digest(...,'sha256')` hashed only the three executable entry files.
A selected installed `@openai/codex/package.json` metadata read reported version,
license and the optional Linux ARM64 package. Credential stores were not read.

```sh
claude --help
codex app-server --help
codex app-server generate-json-schema --help
codex app-server generate-ts --help
```

All exited 0. Read-only Codex researcher also ran `codex login --help` (exit 0;
help only, no login). Codex metadata commands warned about denied optional PATH
aliases. OpenCode's initial version read exited 1 on a log-file EPERM; root
retried `--version` and `--help` with only child XDG paths/cwd isolated:

```python
with tempfile.TemporaryDirectory(prefix='markhor-opencode-inventory-') as d:
    env = os.environ.copy()
    env.update({k: d+'/'+k.lower() for k in [
        'XDG_DATA_HOME','XDG_CONFIG_HOME','XDG_CACHE_HOME','XDG_STATE_HOME']})
    r = subprocess.run(['/opt/homebrew/bin/opencode','--version'],
                       cwd=d, env=env, capture_output=True, text=True, timeout=20)
```

Result: `opencode v2.0.32`, exit 0, no stderr. A second temporary-dir invocation
with `--help` exited 0 and listed v2 `serve`, `service`, `api` and native session
flags. No server or auth command was run.

## Schema generation and primary-source reads

Python `TemporaryDirectory(prefix='markhor-codex-schema-')` supplied the actual
output directory to:

```sh
codex app-server generate-json-schema --out <temporary-directory>
```

Exit 0, 320 JSON files, no stdout; same optional PATH alias warning. No
`--experimental` flag; no handshake/turn/server listener. Each JSON file was
hashed. Aggregate hash uses UTF-8 sorted `relative-path TAB sha256 LF` records:
`3adbbbfcc66fae72c53458130b9b2f2565c041b2eba4160b6f1bbe314973ed82`.
Selected hashes and byte sizes are in `schema-pins.json`. Temporary output was
removed. TypeScript generator was inspected by help only, not executed.

Public web reads and Python stdlib `urllib.request` GETs fetched official docs,
GitHub repository metadata/commits/tags/licenses/raw files and the pinned npm
package. Exact URLs, revisions, timestamps, bytes and hashes are in the three
pin JSON files. Python used `json.load`, `hashlib.sha256`, and in-memory
`tarfile.open(...,mode='r:gz')` to read package types/metadata without installing,
extracting to a native store, or executing scripts. Selected declarations and
OpenAPI paths were inspected with `rg`, `sed` and Python JSON reads.

Initial sandbox public HTTP requests failed DNS (`Errno 8`); web GitHub API
reads also reported inaccessible URLs. Read-only public-network escalation
succeeded, and a read-only GitHub connector fetched Codex tag/schema objects.
Claude TS web reference exceeded 4 MiB; pinned npm declarations resolved that
source gap. OpenCode v2 release endpoint returned 404, but tag/source GETs
succeeded. GitHub `/license` returned 404 for Claude repositories; direct pinned
`LICENSE.md` succeeded and established reserved-rights terms. No credentials or
HTTP authentication were supplied to these public requests.

## Acceptance and final verification

T50 used a separate context-free read-only agent; exact input, observed revision,
reported commands and result are in `fresh-agent-readback.md`. T01 remains blocked;
T51 has a bounded scope audit only. Final root checks executed after the packet/state edits:
`python3 agent-workspace-plan/tools/check_plan.py` and `git diff --check`, exit 0.
Python stdlib assertions reloaded every JSON file, resolved local evidence links,
read each original manifest file through `git show 004c10f:<path>`, checked all
45 runtime results/53 scenario statuses/25 ticket dispositions, compared fetched
schema/type hashes and checked absence of app/dependency/hosting manifests.
All passed. Exact result lines:

```text
BASELINE HASH CHECK PASSED: 30/30 original entries at 004c10f
EVIDENCE CHECK PASSED: JSON and links valid; 45/45 native results unknown/not live tested; T01 blocked/T50 process passed/T51 not_run; 24 later tickets not_started
PIN CHECK PASSED: Codex generated/upstream ClientRequest match; OpenCode schema and Claude declaration hashes match fetched bytes
SCOPE CHECK PASSED: no application/dependency/hosting manifests; new evidence Markdown files <=200 lines
```

Independent read-only source/evidence review also ran plan/diff and status
assertions with no actionable findings. No application formatter/build/test
commands exist to run.


## Source-coverage clarification addendum

After checkpoint `a9ea218`, local reads of instructions/status/decisions/research
and existing pins established scope. No new upstream fetch or provider action ran.
The read-only OpenCode researcher confirmed exact already-inspected paths, with
full-file versus selected-line/schema inspection separated in `source-inspection.md`.
Plan checker and `git diff --check` passed. Python assertions verified all 20
original source IDs, all ten repository inspection scopes, exact inspected pins,
and unchanged T01/T50/T51 statuses. Result: `COVERAGE CHECK PASSED`.
