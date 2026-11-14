/* word unless a thought is newest */
export type StatusForm = "word" | "thinking" | "thought";

/* thinking ends after this idle time; same as the phone */
export const THINK_IDLE_MS = 1_500;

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

      return now - thought.last < THINK_IDLE_MS ? "thinking" : "thought";
    },
    thoughtMs: () => (thought === null ? 0 : thought.last - thought.first),
  };
}

/* the phone's thinking_line, in whole seconds */
export function thinkingLine(elapsedS: number, thoughtS: number, idleMs: number): string {
  if (idleMs < THINK_IDLE_MS) {
    return `${elapsedS}s · thinking…`;
  }

  return `${elapsedS}s · thought for ${Math.max(1, thoughtS)}s`;
}

const whole = (ms: number): number => Math.max(0, Math.floor(ms / 1_000));

export function statusSeconds(form: StatusForm, turnMs: number, thoughtMs: number): string | null {
  switch (form) {
    case "word": {
      return null;
    }
    case "thinking": {
      return thinkingLine(whole(turnMs), whole(thoughtMs), 0);
    }
    case "thought": {
      return thinkingLine(whole(turnMs), whole(thoughtMs), THINK_IDLE_MS);
    }
  }
}
