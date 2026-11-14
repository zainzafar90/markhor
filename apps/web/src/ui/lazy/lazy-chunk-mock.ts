/* dev: ?chunk=fail once, ?chunk=stuck always */
function mockChunkMode(): "fail" | "stuck" | null {
  if (!import.meta.env?.DEV) {
    return null;
  }

  const value = new URLSearchParams(globalThis.location?.search ?? "").get("chunk");

  return value === "fail" || value === "stuck" ? value : null;
}

/* throws like a browser would */
export function createChunkGate(): () => void {
  let attempts = 0;

  return () => {
    const mode = mockChunkMode();

    attempts += 1;

    if (mode === "stuck" || (mode === "fail" && attempts === 1)) {
      throw new TypeError("Failed to fetch dynamically imported module: mock");
    }
  };
}
