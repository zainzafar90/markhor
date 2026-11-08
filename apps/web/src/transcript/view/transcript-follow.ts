const STICK_DISTANCE_PX = 72;
const AT_BOTTOM_PX = 1;

export type FollowState = {
  stuck: boolean;
  /* scrollTop at the previous reading or follow write */
  lastTop: number | null;
  followWrite?: number | null;
  /* furthest scrollTop at the previous reading */
  lastMax?: number | null;
};

export type ScrollReading = { scrollTop: number; scrollHeight: number; clientHeight: number };

/* content growth never stops following; reader input does */
export function keepsFollowing(
  state: FollowState,
  reading: ScrollReading,
  pointerDown = false,
): boolean {
  const gap = reading.scrollHeight - reading.scrollTop - reading.clientHeight;

  /* late event from earlier write; no scroll */
  if (state.lastTop === reading.scrollTop) {
    return state.stuck;
  }

  if (gap <= AT_BOTTOM_PX) {
    return true;
  }

  const scrolledUp = state.lastTop !== null && reading.scrollTop < state.lastTop;

  if (scrolledUp) {
    return state.stuck && state.followWrite === reading.scrollTop && !pointerDown;
  }

  return gap < STICK_DISTANCE_PX || state.stuck;
}

/* null top: a swap is not scrolling up */
export function followLatest(): FollowState {
  return { stuck: true, lastTop: null, followWrite: null, lastMax: null };
}

/* only a shorter page clamps scrollTop */
export function shrankUnderReader(state: FollowState, reading: ScrollReading): boolean {
  const max = reading.scrollHeight - reading.clientHeight;

  return state.lastMax != null && max < state.lastMax;
}
