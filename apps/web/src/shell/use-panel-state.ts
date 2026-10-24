import { useCallback, useState } from "react";

const STORAGE_KEY = "zenro.session-panel";

export type RightPane = "panel" | "diff" | "closed";

/* storage can throw in private windows; it's a convenience */
function readDesktopOpen(): boolean {
  try {
    return window.localStorage.getItem(STORAGE_KEY) !== "closed";
  } catch {
    return true;
  }
}

function writeDesktopOpen(open: boolean): void {
  try {
    window.localStorage.setItem(STORAGE_KEY, open ? "open" : "closed");
  } catch (error) {
    console.warn("zenro: session panel state not saved", error);
  }
}

/* phones start closed and never remember */
export function usePanelState(isPhone: boolean): {
  pane: RightPane;
  togglePanel(): void;
  openDiff(): void;
  closeDiff(): void;
  close(): void;
} {
  const [desktopOpen, setDesktopOpen] = useState(readDesktopOpen);
  const [phoneOpen, setPhoneOpen] = useState(false);
  const [diff, setDiff] = useState(false);
  const panelOpen = isPhone ? phoneOpen : desktopOpen;

  const setOpen = useCallback(
    (open: boolean) => {
      if (isPhone) {
        setPhoneOpen(open);
        return;
      }

      setDesktopOpen(open);
      writeDesktopOpen(open);
    },
    [isPhone],
  );

  let pane: RightPane = "closed";

  if (diff) {
    pane = "diff";
  } else if (panelOpen) {
    pane = "panel";
  }

  return {
    pane,
    togglePanel: () => {
      setDiff(false);
      setOpen(!panelOpen || diff);
    },
    openDiff: () => setDiff(true),
    closeDiff: () => setDiff(false),
    close: () => {
      setDiff(false);
      setOpen(false);
    },
  };
}
