import assert from "node:assert/strict";

import { createReader } from "./voice-reader.ts";
import type { ReadOwner, Reader, ReadState } from "./voice-reader-types.ts";
import type { Segment } from "./voice-speakable.ts";
import type { Availability, SpeakEvents, Synthesizer } from "./voice-synth-types.ts";

export type Spoken = {
  text: string;
  rate: number;
  events: SpeakEvents;
  paused: boolean;
  cancelled: boolean;
};

export function fakeSynth(availability: Availability = { kind: "ready" }): {
  synth: Synthesizer;
  spoken: Spoken[];
} {
  const spoken: Spoken[] = [];
  const synth: Synthesizer = {
    kind: "mock",
    availability: () => availability,
    subscribe: () => () => {},
    speak(text, rate, events) {
      const entry: Spoken = { text, rate, events, paused: false, cancelled: false };

      spoken.push(entry);

      return {
        pause: () => (entry.paused = true),
        resume: () => (entry.paused = false),
        cancel: () => (entry.cancelled = true),
      };
    },
  };

  return { synth, spoken };
}

export const OWNER: ReadOwner = { conversationId: "c1", runId: "r1" };

export const pieces: Segment[] = ["one", "two", "three"].map((text, index) => ({
  blockId: "b1",
  blockIndex: index,
  text,
}));

export function setup(rate = 1) {
  const fake = fakeSynth();
  let speed = rate;
  const reader = createReader({ synth: () => fake.synth, rate: () => speed });

  return {
    reader,
    spoken: fake.spoken,
    setSpeed: (next: number) => (speed = next),
  };
}

export function last(spoken: Spoken[]): Spoken {
  const entry = spoken.at(-1);

  assert.ok(entry, "nothing was spoken");

  return entry;
}

export function reading(reader: Reader): Extract<ReadState, { kind: "reading" }> {
  const state = reader.state();

  if (state.kind !== "reading") {
    assert.fail(`expected a reading, got ${state.kind}`);
  }

  return state;
}
