/* whole seconds left; zero once the link is no longer valid */
export function secondsLeft(expiresAtUnix: number, nowMs: number): number {
  return Math.max(0, Math.ceil(expiresAtUnix - nowMs / 1_000));
}

export function countdownText(seconds: number): string {
  if (seconds <= 0) {
    return "Expired";
  }

  const minutes = Math.floor(seconds / 60);
  const rest = String(seconds % 60).padStart(2, "0");

  return `${minutes}:${rest}`;
}
