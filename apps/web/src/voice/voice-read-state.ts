import { useSyncExternalStore } from "react";

import type { ReadOwner, ReadState } from "./voice-reader-types.ts";
import { reader } from "./voice-read-aloud.ts";
import { pickSynthesizer } from "./voice-synth-source.ts";

export function useReadState(): ReadState {
  return useSyncExternalStore(reader.subscribe, reader.state);
}

export type Ability = { kind: "none" } | { kind: "ready" } | { kind: "blocked"; message: string };

function abilityKey(): string {
  const synth = pickSynthesizer();

  if (synth === null) {
    return "none";
  }

  const availability = synth.availability();

  return availability.kind === "ready" ? "ready" : `blocked:${availability.message}`;
}

function subscribeAbility(listener: () => void): () => void {
  return pickSynthesizer()?.subscribe(listener) ?? (() => {});
}

export function useAbility(): Ability {
  const key = useSyncExternalStore(subscribeAbility, abilityKey);

  if (key === "ready" || key === "none") {
    return { kind: key };
  }

  return { kind: "blocked", message: key.slice("blocked:".length) };
}

export function isMine(state: ReadState, owner: ReadOwner): boolean {
  return (
    state.kind !== "idle" &&
    state.owner.conversationId === owner.conversationId &&
    state.owner.runId === owner.runId
  );
}
