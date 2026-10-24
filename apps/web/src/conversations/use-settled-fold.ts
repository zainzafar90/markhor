import { useCallback, useState } from "react";

const STORAGE_KEY = "zenro.sidebar.settled";

/* storage can throw in private windows */
function readOpen(): boolean {
  try {
    return window.localStorage.getItem(STORAGE_KEY) === "open";
  } catch (error) {
    console.warn("zenro: settled fold state unreadable", error);
    return false;
  }
}

function writeOpen(open: boolean): void {
  try {
    window.localStorage.setItem(STORAGE_KEY, open ? "open" : "closed");
  } catch (error) {
    console.warn("zenro: settled fold state not saved", error);
  }
}

export function useSettledFold(): [boolean, (open: boolean) => void] {
  const [open, setOpen] = useState(readOpen);

  const change = useCallback((next: boolean) => {
    setOpen(next);
    writeOpen(next);
  }, []);

  return [open, change];
}
