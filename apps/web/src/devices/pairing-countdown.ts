/* whole seconds left of the server's ttl; elapsed is from a monotonic timer */
export function secondsLeft(ttlSecs: number, elapsedMs: number): number {
  return Math.max(0, Math.ceil(ttlSecs - Math.max(0, elapsedMs) / 1_000));
}

export function countdownText(seconds: number): string {
  if (seconds <= 0) {
    return "Expired";
  }

  const minutes = Math.floor(seconds / 60);
  const rest = String(seconds % 60).padStart(2, "0");

  return `${minutes}:${rest}`;
}
