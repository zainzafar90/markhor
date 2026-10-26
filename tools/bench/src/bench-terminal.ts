import { serverGroup } from "./bench-composer.ts";
import { terminalGates, terminalNotes } from "./bench-gates-terminal.ts";
import { measureChunks } from "./bench-terminal-chunks.ts";
import { terminalSizes } from "./bench-sizes-terminal.ts";
import { runTerminal } from "./scenario-terminal.ts";

export const terminalRun = serverGroup(
  "S41 terminal",
  async ({ artifacts, quick }) => {
    const server = await runTerminal(artifacts, terminalSizes(quick));

    return { ...server, chunks: await measureChunks(artifacts.webDir) };
  },
  terminalGates,
  terminalNotes,
);
