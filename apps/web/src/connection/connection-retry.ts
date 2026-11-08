/* null: the retry time is unknown */
export function retryCountdownText(retryAt: number | null, now: number): string | null {
  if (retryAt === null) {
    return null;
  }

  const seconds = Math.ceil((retryAt - now) / 1_000);

  return seconds > 0 ? `Reconnecting in ${seconds}s.` : "Reconnecting.";
}
