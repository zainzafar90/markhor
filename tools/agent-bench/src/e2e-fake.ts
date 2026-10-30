import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { mkdtemp, readdir, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

import { makeFixture, type Fixture } from "./e2e-fixture.ts";
import { startFakeMarkhor } from "./e2e-server.ts";
import { loadPlan } from "./plan-spec.ts";
import { loadPrices } from "./prices.ts";
import { buildReport } from "./report-build.ts";
import { loadAllRuns } from "./run-store.ts";
import { checkGold } from "./task-grade.ts";
import { loadTask } from "./task-spec.ts";
import { markhorCall, type MarkhorServer } from "./markhor-client.ts";

const MARKHOR_ROOT = resolve(import.meta.dirname, "../../..");
const MAIN = resolve(import.meta.dirname, "agent-bench-main.ts");

function harness(home: string, fixture: Fixture, server: MarkhorServer) {
  const args = [
    MAIN,
    "run",
    "--plan",
    fixture.planPath,
    "--tasks",
    fixture.tasksDir,
    "--work",
    join(home, "work"),
    "--server",
    server.origin,
    "--token-file",
    join(home, "token"),
    "--agent-override",
    "fake",
    "--out",
    join(home, "out"),
  ];

  return spawn(process.execPath, args, { stdio: ["ignore", "inherit", "inherit"] });
}

function finished(child: ReturnType<typeof spawn>): Promise<number | null> {
  return new Promise((done) => child.once("exit", (code) => done(code)));
}

async function hangRunStarted(home: string): Promise<boolean> {
  const runs = await loadAllRuns({ work: join(home, "work"), plan: "e2e-fake" });

  return runs.some(
    (run) =>
      run.state.task === "fake-hang" &&
      run.state.chats.some((chat) =>
        chat.turns.some((turn) => turn.runId !== null && turn.end === null),
      ),
  );
}

function listLength(reply: Record<string, unknown>): number {
  return Array.isArray(reply["conversations"]) ? reply["conversations"].length : 0;
}

async function conversationCount(server: MarkhorServer): Promise<number> {
  const open = await markhorCall(server, "GET", "/v1/conversations?archived=false");
  const archived = await markhorCall(server, "GET", "/v1/conversations?archived=true");
  return listLength(open) + listLength(archived);
}

async function latestReport(home: string): Promise<unknown> {
  const dir = join(home, "out/tools/agent-bench/results");
  const files = (await readdir(dir)).toSorted();

  return JSON.parse(await readFile(join(dir, files.at(-1) ?? ""), "utf8"));
}

async function main(): Promise<void> {
  const home = await mkdtemp(join(tmpdir(), "agent-bench-e2e-"));
  const fixture = await makeFixture(home);
  const markhor = await startFakeMarkhor(MARKHOR_ROOT, home);
  const { server } = markhor;

  try {
    await writeFile(join(home, "token"), server.token, { mode: 0o600 });

    const roots = { work: join(home, "work"), markhorRoot: MARKHOR_ROOT };
    const gold = await checkGold(
      roots,
      "gold",
      await loadTask(fixture.tasksDir, "fake-approval"),
      join(home, "gold"),
    );

    assert.equal(gold.valid, true, `gold check: ${JSON.stringify(gold)}`);
    console.log("e2e: gold check valid; starting a run to kill");

    const first = harness(home, fixture, server);

    for (let waited = 0; !(await hangRunStarted(home)); waited += 200) {
      assert.ok(waited < 60_000, "the hang run never started");
      await new Promise((done) => setTimeout(done, 200));
    }

    first.kill("SIGKILL");
    await finished(first);
    console.log("e2e: killed the harness mid-run; resuming");
    assert.equal(await finished(harness(home, fixture, server)), 0, "resumed run failed");

    const conversations = await conversationCount(server);

    assert.equal(await finished(harness(home, fixture, server)), 0, "third start failed");
    assert.equal(
      await conversationCount(server),
      conversations,
      "a finished plan started new chats",
    );

    const plan = await loadPlan(fixture.planPath);
    const prices = await loadPrices(resolve(import.meta.dirname, "../prices.json"));
    const report = buildReport(
      plan,
      await loadAllRuns({ work: roots.work, plan: plan.name }),
      prices,
    );
    const runs = report.runs;

    assert.deepEqual(
      await latestReport(home),
      JSON.parse(JSON.stringify(report)),
      "report is pure",
    );
    const worktrees = await markhorCall(server, "GET", "/v1/worktrees");

    assert.equal(runs.length, 12, "3 tasks x 4 arms");
    assert.ok(
      runs.every((run) => run.stage === "graded" && run.accepted === false),
      "0 accepted",
    );
    assert.ok(
      runs.some((run) => run.task === "fake-hang" && run.capped),
      "hang runs are capped",
    );
    assert.ok(
      runs.some((run) => run.metrics.approvals > 0) &&
        runs.some((run) => run.metrics.questions > 0),
    );
    assert.ok(runs.filter((run) => run.arm === "review").every((run) => run.metrics.turns === 3));
    assert.deepEqual(worktrees["worktrees"], [], "every worktree removed");
    console.log(`e2e: passed; ${runs.length} runs graded, report in ${join(home, "out")}`);
    if (process.env["E2E_KEEP"] === undefined) {
      await rm(home, { recursive: true, force: true });
    }
  } finally {
    await markhor.stop();
  }
}

await main();
