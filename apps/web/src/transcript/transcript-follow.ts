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

  /* a late event of an earlier write: nothing scrolled */
  if (state.lastTop === reading.scrollTop) {
    return state.stuck;
  }

  if (gap <= AT_BOTTOM_PX) {
    return true;
  }

  const scrolledUp = state.lastTop !== null && reading.scrollTop < state.lastTop;

  if (scrolledUp) {
    return false;
  }

  return gap < STICK_DISTANCE_PX || state.stuck;
}
