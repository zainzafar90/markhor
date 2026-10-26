import type { Clock } from "./voice-mode-types.ts";

export const browserClock: Clock = {
  now: () => performance.now(),
  later(fn, ms) {
    const id = setTimeout(fn, ms);

    return () => clearTimeout(id);
  },
  every(fn, ms) {
    const id = setInterval(fn, ms);

    return () => clearInterval(id);
  },
};
