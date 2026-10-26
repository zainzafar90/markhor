import { serverGroup } from "./bench-composer.ts";
import { terminalGates, terminalNotes } from "./bench-gates-terminal.ts";
import { readChunkSizes } from "./bench-chunk-read.ts";
import { terminalSizes } from "./bench-sizes-terminal.ts";
import { runTerminal } from "./scenario-terminal.ts";

export const terminalRun = serverGroup(
  "S41 terminal",
  async ({ artifacts, quick }) => {
    const server = await runTerminal(artifacts, terminalSizes(quick));

    return { ...server, chunks: await readChunkSizes("terminal", artifacts.webDir) };
  },
  terminalGates,
  terminalNotes,
);
