export type MicOwner = "voice" | "dictation";

export type MicClaims = {
  /* null when taken; the returned function frees it */
  claim(owner: MicOwner): (() => void) | null;
  owner(): MicOwner | null;
  subscribe(listener: () => void): () => void;
};

/* one microphone: dictation and voice mode never hold it together */
export function createMicClaims(): MicClaims {
  let held: { owner: MicOwner } | null = null;
  const listeners = new Set<() => void>();
  const changed = (): void => listeners.forEach((listener) => listener());

  return {
    claim(owner) {
      if (held !== null) {
        return null;
      }

      const mine = { owner };

      held = mine;
      changed();

      return () => {
        if (held === mine) {
          held = null;
          changed();
        }
      };
    },
    owner: () => held?.owner ?? null,
    subscribe(listener) {
      listeners.add(listener);

      return () => void listeners.delete(listener);
    },
  };
}

export const micClaims = createMicClaims();
