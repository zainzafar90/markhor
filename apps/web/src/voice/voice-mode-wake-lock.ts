type Sentinel = { release(): Promise<void> };

export type WakeLockApi = { request(type: "screen"): Promise<Sentinel> };

function isWakeLockApi(value: unknown): value is WakeLockApi {
  return (
    typeof value === "object" &&
    value !== null &&
    typeof Reflect.get(value, "request") === "function"
  );
}

export function browserWakeLock(): WakeLockApi | null {
  const api: unknown = Reflect.get(navigator, "wakeLock");

  return isWakeLockApi(api) ? api : null;
}

function giveBack(sentinel: Sentinel): void {
  sentinel.release().catch((error: unknown) => console.warn("markhor: wake lock release", error));
}

export function holdScreen(api: WakeLockApi | null): () => void {
  let released = false;
  let sentinel: Sentinel | null = null;

  api?.request("screen").then(
    (granted) => {
      if (released) {
        giveBack(granted);
      } else {
        sentinel = granted;
      }
    },
    (error: unknown) => console.warn("markhor: the screen may sleep in voice mode", error),
  );

  return () => {
    if (released) {
      return;
    }

    released = true;

    if (sentinel !== null) {
      giveBack(sentinel);
    }
  };
}
