export type BrowserClock = {
  now(): number;
  later(fn: () => void, ms: number): () => void;
  every(fn: () => void, ms: number): () => void;
};

export const browserClock: BrowserClock = {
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
