import { formatElapsed } from "../run/transcript-run-clock.ts";

/* word unless a thought is newest */
export type StatusForm = "word" | "thinking" | "thought";

/* no growth this long: the thought has ended */
export const THOUGHT_QUIET_MS = 2_000;

export type Newest = { id: string; kind: string; length: number } | null;

type Thought = { id: string; first: number; last: number; length: number };

export type ThoughtTracker = {
  observe(newest: Newest, now: number): void;
  form(now: number): StatusForm;
  thoughtMs(): number;
};

export function createThoughtTracker(): ThoughtTracker {
  let thought: Thought | null = null;

  return {
    observe(newest, now) {
      if (newest?.kind !== "reasoning") {
        thought = null;
      } else if (thought?.id !== newest.id) {
        thought = { id: newest.id, first: now, last: now, length: newest.length };
      } else if (thought.length !== newest.length) {
        thought = { ...thought, last: now, length: newest.length };
      }
    },
    form(now) {
      if (thought === null) {
        return "word";
      }

      return now - thought.last < THOUGHT_QUIET_MS ? "thinking" : "thought";
    },
    thoughtMs: () => (thought === null ? 0 : thought.last - thought.first),
  };
}

/* one-shot thoughts show at least 1s */
export function statusSeconds(form: StatusForm, turnMs: number, thoughtMs: number): string | null {
  const turn = formatElapsed(turnMs);

  switch (form) {
    case "word": {
      return null;
    }
    case "thinking": {
      return `${turn} · thinking…`;
    }
    case "thought": {
      return `${turn} · thought for ${formatElapsed(Math.max(1_000, thoughtMs))}`;
    }
  }
}
