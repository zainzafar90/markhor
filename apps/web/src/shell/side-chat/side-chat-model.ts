/* open chat is never its own side chat */
export function sideChoice(selected: string | null, id: string): string | null {
  return id === selected ? null : id;
}

/* desktop columns only */
export function shownSide(
  side: string | null,
  selected: string | null,
  desktop: boolean,
): string | null {
  return desktop && side !== selected ? side : null;
}
