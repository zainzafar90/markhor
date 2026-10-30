import { homedir } from "node:os";
import { join, resolve } from "node:path";
import { parseArgs } from "node:util";

import { goldCommand } from "./cmd-gold.ts";
import { reportCommand } from "./cmd-report.ts";
import { readToken, runCommand } from "./cmd-run.ts";
import { loadPlan } from "./plan-spec.ts";
import { loadPrices } from "./prices.ts";

const MARKHOR_ROOT = resolve(import.meta.dirname, "../../..");
const BENCH_ROOT = resolve(import.meta.dirname, "..");

const USAGE = `usage:
  pnpm bench gold [--work DIR] [--tasks DIR] TASK...
  pnpm bench run --plan FILE [--work DIR] --server URL --token-file FILE [--tasks DIR] [--agent-override fake]
  pnpm bench report --plan FILE [--work DIR] [--out DIR]`;

async function main(): Promise<void> {
  const { values, positionals } = parseArgs({
    allowPositionals: true,
    options: {
      work: { type: "string", default: join(homedir(), "agent-bench") },
      plan: { type: "string" },
      server: { type: "string" },
      "token-file": { type: "string" },
      "agent-override": { type: "string" },
      out: { type: "string", default: MARKHOR_ROOT },
      tasks: { type: "string", default: join(BENCH_ROOT, "tasks") },
    },
  });
  const [command, ...rest] = positionals;
  const roots = { work: resolve(values.work), markhorRoot: MARKHOR_ROOT };
  const tasksDir = resolve(values.tasks);

  if (command === "gold" && rest.length > 0) {
    await goldCommand(roots, tasksDir, rest);
    return;
  }

  if (values.plan === undefined || (command !== "run" && command !== "report")) {
    console.error(USAGE);
    process.exitCode = 2;
    return;
  }

  const plan = await loadPlan(resolve(values.plan));
  const prices = await loadPrices(join(BENCH_ROOT, "prices.json"));

  if (command === "run") {
    if (values.server === undefined || values["token-file"] === undefined) {
      throw new Error("run needs --server and --token-file");
    }

    const server = {
      origin: values.server.replace(/\/+$/, ""),
      token: await readToken(values["token-file"]),
    };

    await runCommand(plan, roots, tasksDir, server, values["agent-override"] ?? null);
  }

  const written = await reportCommand(
    plan,
    { work: roots.work, plan: plan.name },
    prices,
    resolve(values.out),
  );

  console.log(`agent-bench: wrote ${written.join(" and ")}`);
}

await main();
