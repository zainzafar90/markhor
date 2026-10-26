import { chmod, mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";

/* a node CLI starts in about this long; the probes must overlap it */
export const START_MS = 150;
const TICK_MS = 100;

type Fake = { name: string; version: string; answer: string };

const OPENCODE_LIST =
  "┌  Credentials ~/x/auth.json\\n│\\n●  Anthropic oauth\\n│\\n└  1 credentials\\n";

const FAKES: readonly Fake[] = [
  {
    name: "claude",
    version: "2.1.310 (Claude Code)",
    answer: `if (args[0] === "auth") out('{"loggedIn":true,"email":"bench@example.com"}');`,
  },
  {
    name: "codex",
    version: "codex-cli 0.164.0",
    answer: `if (args[0] === "login") out("Logged in using ChatGPT");`,
  },
  {
    name: "opencode",
    version: "2.1.4",
    answer: `if (args[0] === "auth") out("${OPENCODE_LIST}");`,
  },
  {
    name: "pi",
    version: "1.4.0",
    answer: `if (args[0] === "auth") out(JSON.stringify({ status: args.includes("anthropic") ? "ready" : "not_ready" }));`,
  },
];

/* update prints its tick number and the time it printed it */
function script(fake: Fake, log: string, ticks: number): string {
  return `#!${process.execPath}
const fs = require("node:fs");
const args = process.argv.slice(2);
const out = (text) => process.stdout.write(text + "\\n");
fs.appendFileSync(${JSON.stringify(log)}, args.join(" ") + "\\n");
if (args[0] === "update" || args[0] === "upgrade") {
  let tick = 0;
  const timer = setInterval(() => {
    tick += 1;
    out("tick " + tick + " " + Date.now());
    if (tick >= ${ticks}) { clearInterval(timer); }
  }, ${TICK_MS});
} else setTimeout(() => {
  if (args[0] === "--version") out(${JSON.stringify(fake.version)});
  ${fake.answer}
}, ${START_MS});
`;
}

/* fake CLIs on a folder that becomes the server's PATH; every call is logged */
export async function writeFakeClis(dir: string, log: string, ticks: number): Promise<void> {
  await mkdir(dir, { recursive: true });

  for (const fake of FAKES) {
    const path = join(dir, fake.name);

    await writeFile(path, script(fake, log, ticks));
    await chmod(path, 0o755);
  }
}
