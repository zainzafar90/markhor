type Sentinel = { release(): Promise<void> };

/* the screen wake lock subset voice mode uses */
export type WakeLockApi = { request(type: "screen"): Promise<Sentinel> };

function isWakeLockApi(value: unknown): value is WakeLockApi {
  return (
    typeof value === "object" &&
    value !== null &&
    typeof Reflect.get(value, "request") === "function"
  );
}

/* null where the browser has no wake lock */
export function browserWakeLock(): WakeLockApi | null {
  const api: unknown = Reflect.get(navigator, "wakeLock");

  return isWakeLockApi(api) ? api : null;
}

function giveBack(sentinel: Sentinel): void {
  sentinel.release().catch((error: unknown) => console.warn("zenro: wake lock release", error));
}

/* keeps the phone screen awake; the returned function lets go */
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
    (error: unknown) => console.warn("zenro: the screen may sleep in voice mode", error),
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
