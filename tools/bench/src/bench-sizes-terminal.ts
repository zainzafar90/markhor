/* S41: keystroke samples, flood bytes, idle seconds */
export type TerminalSizes = { echoSamples: number; floodBytes: number; idleSeconds: number };

export const TERMINAL_FULL: TerminalSizes = {
  echoSamples: 200,
  floodBytes: 20_000_000,
  idleSeconds: 5,
};

export const TERMINAL_QUICK: TerminalSizes = { ...TERMINAL_FULL, echoSamples: 60 };

export function terminalSizes(quick: boolean): TerminalSizes {
  return quick ? TERMINAL_QUICK : TERMINAL_FULL;
}
