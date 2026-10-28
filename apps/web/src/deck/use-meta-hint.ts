import { useEffect, useState } from "react";

const HOLD_MS = 300;

/* true once ⌘ has been held alone for 300 ms */
export function useMetaHint(): boolean {
  const [held, setHeld] = useState(false);

  useEffect(() => {
    let timer: number | null = null;

    const stop = (): void => {
      if (timer !== null) {
        window.clearTimeout(timer);
        timer = null;
      }

      setHeld(false);
    };
    const down = (event: KeyboardEvent): void => {
      if (event.key !== "Meta") {
        stop();
        return;
      }

      if (timer === null) {
        timer = window.setTimeout(() => setHeld(true), HOLD_MS);
      }
    };
    const up = (event: KeyboardEvent): void => {
      if (event.key === "Meta") {
        stop();
      }
    };

    window.addEventListener("keydown", down);
    window.addEventListener("keyup", up);
    window.addEventListener("blur", stop);

    return () => {
      window.removeEventListener("keydown", down);
      window.removeEventListener("keyup", up);
      window.removeEventListener("blur", stop);
      stop();
    };
  }, []);

  return held;
}
