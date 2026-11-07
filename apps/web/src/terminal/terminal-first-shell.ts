export type FirstShellState = {
  shown: boolean;
  ready: boolean;
  listed: number;
  opening: boolean;
  decided: boolean;
};

export type FirstShellStep = "wait" | "done" | "open" | "consume";

/* decided once per view */
export function firstShellStep(state: FirstShellState): FirstShellStep {
  if (!state.shown || !state.ready) {
    return "wait";
  }

  if (state.decided) {
    return "done";
  }

  return state.listed === 0 && !state.opening ? "open" : "consume";
}
