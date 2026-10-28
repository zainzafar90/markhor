export function shellEscape(
  event: Pick<KeyboardEvent, "key" | "defaultPrevented">,
  dialogOpen: boolean,
): boolean {
  return event.key === "Escape" && !event.defaultPrevented && !dialogOpen;
}

export function sheetFocusIndex(current: number, count: number, backwards: boolean): number | null {
  if (count === 0) {
    return null;
  }

  if (current === -1) {
    return backwards ? count - 1 : 0;
  }

  if (backwards && current === 0) {
    return count - 1;
  }

  return !backwards && current === count - 1 ? 0 : null;
}

export function sidebarFocusTarget(
  inside: boolean,
  listVisible: boolean,
  openerVisible: boolean,
): "opener" | "toggle" | null {
  if (!inside || listVisible) {
    return null;
  }

  return openerVisible ? "opener" : "toggle";
}
