/* a phone or tablet: no cmd-click, no editor to open */
export function isTouchOnly(): boolean {
  return window.matchMedia("(hover: none) and (pointer: coarse)").matches;
}
