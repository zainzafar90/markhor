export const STICK_DISTANCE_PX = 72;

export type FollowState = {
  stuck: boolean;
  /* scrollTop the follow effect last wrote */
  followTop: number | null;
};

export type ScrollReading = { scrollTop: number; scrollHeight: number; clientHeight: number };

/* content growth alone never stops following; scrolling up does */
export function keepsFollowing(state: FollowState, reading: ScrollReading): boolean {
  const gap = reading.scrollHeight - reading.scrollTop - reading.clientHeight;

  if (gap < STICK_DISTANCE_PX) {
    return true;
  }

  const scrolledUp = state.followTop === null || reading.scrollTop < state.followTop;

  return state.stuck && !scrolledUp;
}
