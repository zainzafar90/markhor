/* mm:ss under an hour, h:mm:ss over */
export function formatRunClock(ms: number): string {
  const total = Number.isFinite(ms) && ms > 0 ? Math.floor(ms / 1_000) : 0;
  const hours = Math.floor(total / 3_600);
  const minutes = Math.floor((total % 3_600) / 60);
  const seconds = String(total % 60).padStart(2, "0");

  if (hours === 0) {
    return `${String(minutes).padStart(2, "0")}:${seconds}`;
  }

  return `${hours}:${String(minutes).padStart(2, "0")}:${seconds}`;
}
