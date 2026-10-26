import type { PanelWidth } from "./use-shell-width.ts";

export type PanelTab = "diff" | "pr" | "files";

export type RightPane = "panel" | PanelTab | "closed";

/* saved per width class; phones never remember */
export type PanelMemory = { wide: boolean; medium: boolean };

/* lives only inside the width class it was set in; one tab shows at a time */
export type PanelMoment = { width: PanelWidth; phoneOpen: boolean; tab: PanelTab | null };

export type PanelState = { memory: PanelMemory; moment: PanelMoment | null };

export type PanelAction =
  | "toggle"
  | "open-diff"
  | "close-diff"
  | "open-pr"
  | "close-pr"
  | "open-files"
  | "close-files"
  | "close";

/* wide opens as a column; medium never opens a sheet unasked */
export const DEFAULT_MEMORY: PanelMemory = { wide: true, medium: false };

function momentAt(state: PanelState, width: PanelWidth): PanelMoment {
  const moment = state.moment;

  if (moment && moment.width === width) {
    return moment;
  }

  return { width, phoneOpen: false, tab: null };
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
  const { tab } = momentAt(state, width);

  if (tab !== null) {
    return tab;
  }

  return panelOpenAt(state, width) ? "panel" : "closed";
}

function withPanel(state: PanelState, width: PanelWidth, open: boolean): PanelState {
  const moment = { ...momentAt(state, width), tab: null };

  if (width === "phone") {
    return { memory: state.memory, moment: { ...moment, phoneOpen: open } };
  }

  return { memory: { ...state.memory, [width]: open }, moment };
}

function showing(state: PanelState, width: PanelWidth, tab: PanelTab | null): PanelState {
  return { memory: state.memory, moment: { ...momentAt(state, width), tab } };
}

/* closing a tab that is not the one showing changes nothing */
function leaving(state: PanelState, width: PanelWidth, tab: PanelTab): PanelState {
  return momentAt(state, width).tab === tab ? showing(state, width, null) : state;
}

export function nextPanelState(
  state: PanelState,
  width: PanelWidth,
  action: PanelAction,
): PanelState {
  switch (action) {
    case "toggle": {
      const open = momentAt(state, width).tab !== null || !panelOpenAt(state, width);

      return withPanel(state, width, open);
    }
    case "open-diff": {
      return showing(state, width, "diff");
    }
    case "close-diff": {
      return leaving(state, width, "diff");
    }
    case "open-pr": {
      return showing(state, width, "pr");
    }
    case "close-pr": {
      return leaving(state, width, "pr");
    }
    case "open-files": {
      return showing(state, width, "files");
    }
    case "close-files": {
      return leaving(state, width, "files");
    }
    case "close": {
      return withPanel(state, width, false);
    }
  }
}
