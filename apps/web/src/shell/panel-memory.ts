import type { PanelWidth } from "./use-shell-width.ts";

export type RightPane = "panel" | "diff" | "closed";

/* saved per width class; phones never remember */
export type PanelMemory = { wide: boolean; medium: boolean };

/* lives only inside the width class it was set in */
export type PanelMoment = { width: PanelWidth; phoneOpen: boolean; diff: boolean };

export type PanelState = { memory: PanelMemory; moment: PanelMoment | null };

export type PanelAction = "toggle" | "open-diff" | "close-diff" | "close";

/* wide opens as a column; medium never opens a sheet unasked */
export const DEFAULT_MEMORY: PanelMemory = { wide: true, medium: false };

function momentAt(state: PanelState, width: PanelWidth): PanelMoment {
  const moment = state.moment;

  if (moment && moment.width === width) {
    return moment;
  }

  return { width, phoneOpen: false, diff: false };
}

function panelOpenAt(state: PanelState, width: PanelWidth): boolean {
  if (width === "phone") {
    return momentAt(state, width).phoneOpen;
  }

  return state.memory[width];
}

/* a moment from another width class is over */
export function seenAt(state: PanelState, width: PanelWidth): PanelState {
  if (state.moment === null || state.moment.width === width) {
    return state;
  }

  return { memory: state.memory, moment: null };
}

export function paneAt(state: PanelState, width: PanelWidth): RightPane {
  if (momentAt(state, width).diff) {
    return "diff";
  }

  return panelOpenAt(state, width) ? "panel" : "closed";
}

function withPanel(state: PanelState, width: PanelWidth, open: boolean): PanelState {
  const moment = { ...momentAt(state, width), diff: false };

  if (width === "phone") {
    return { memory: state.memory, moment: { ...moment, phoneOpen: open } };
  }

  return { memory: { ...state.memory, [width]: open }, moment };
}

export function nextPanelState(
  state: PanelState,
  width: PanelWidth,
  action: PanelAction,
): PanelState {
  const moment = momentAt(state, width);

  switch (action) {
    case "toggle": {
      return withPanel(state, width, moment.diff || !panelOpenAt(state, width));
    }
    case "open-diff": {
      return { memory: state.memory, moment: { ...moment, diff: true } };
    }
    case "close-diff": {
      return { memory: state.memory, moment: { ...moment, diff: false } };
    }
    case "close": {
      return withPanel(state, width, false);
    }
  }
}
