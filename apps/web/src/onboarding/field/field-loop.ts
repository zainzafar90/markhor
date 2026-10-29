export const FIELD_FPS = 12;

export type FieldPlay = {
  hidden: boolean;
  focused: boolean;
  reducedMotion: boolean;
};

/* the field moves only while it is seen, in focus, and motion is welcome */
export function fieldAnimates(play: FieldPlay): boolean {
  return !play.hidden && play.focused && !play.reducedMotion;
}

/* true when enough time has passed for the next frame */
export function frameDue(now: number, last: number | null, fps = FIELD_FPS): boolean {
  return last === null || now - last >= 1000 / fps;
}
