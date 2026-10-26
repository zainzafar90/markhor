import { runOf, type Run } from "./bench-composer.ts";
import { sameForEveryEngine, type PerEngine } from "./bench-engine.ts";
import { terminalGates, terminalNotes } from "./bench-gates-terminal.ts";
import type { GroupContext } from "./bench-group-context.ts";
import { measureChunks } from "./bench-terminal-chunks.ts";
import { terminalSizes } from "./bench-sizes-terminal.ts";
import { runTerminal } from "./scenario-terminal.ts";

/* S41 talks to the server only, so one run stands for every engine */
export async function terminalRun({
  lanes,
  artifacts,
  quick,
}: GroupContext): Promise<PerEngine<Run>> {
  console.log("bench: S41 terminal");

  const server = await runTerminal(artifacts, terminalSizes(quick));
  const measured = { ...server, chunks: await measureChunks(artifacts.webDir) };

  return sameForEveryEngine(
    lanes,
    runOf(terminalGates(measured), terminalNotes(measured), measured),
  );
}
