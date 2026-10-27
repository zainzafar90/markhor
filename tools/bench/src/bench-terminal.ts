import { serverGroup } from "./bench-composer.ts";
import { TERMINAL_MARKERS, terminalGates, terminalNotes } from "./bench-gates-terminal.ts";
import { readIsolation } from "./bench-lazy-isolation.ts";
import { readChunkSizes } from "./bench-chunk-read.ts";
import { terminalSizes } from "./bench-sizes-terminal.ts";
import { runTerminal } from "./scenario-terminal.ts";

export const terminalRun = serverGroup(
  "S41 terminal",
  async ({ artifacts, quick }) => {
    const server = await runTerminal(artifacts, terminalSizes(quick));

    return {
      ...server,
      chunks: await readChunkSizes("terminal", artifacts.webDir),
      isolation: await readIsolation("terminal", artifacts.webDir, TERMINAL_MARKERS),
    };
  },
  terminalGates,
  terminalNotes,
);
