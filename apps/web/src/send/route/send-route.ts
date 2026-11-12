export type SendTarget =
  | { kind: "ok"; environmentId: string }
  | { kind: "refused"; message: string };

/* known comes from the chat's page or snapshot */
export function sendTarget(live: string | null, known: string | null): SendTarget {
  if (known === null) {
    return {
      kind: "refused",
      message:
        live === null
          ? "Not sent: still connecting. Try again in a moment."
          : "Not sent: this chat has not loaded from its server yet.",
    };
  }

  if (live !== null && live !== known) {
    return { kind: "refused", message: "Not sent: this chat's server is not reachable." };
  }

  return { kind: "ok", environmentId: known };
}
