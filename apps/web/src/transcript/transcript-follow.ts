export const STICK_DISTANCE_PX = 72;
const AT_BOTTOM_PX = 1;

export type FollowState = {
  stuck: boolean;
  /* scrollTop at the previous reading or follow write */
  lastTop: number | null;
};

export type ScrollReading = { scrollTop: number; scrollHeight: number; clientHeight: number };

/* content growth alone never stops following; any scroll up does */
export function keepsFollowing(state: FollowState, reading: ScrollReading): boolean {
  const gap = reading.scrollHeight - reading.scrollTop - reading.clientHeight;

  if (gap <= AT_BOTTOM_PX) {
    return true;
  }

  const scrolledUp = state.lastTop !== null && reading.scrollTop < state.lastTop;

  if (scrolledUp) {
    return false;
  }

  return gap < STICK_DISTANCE_PX || state.stuck;
}
