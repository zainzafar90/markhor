/* same input a reader's scroll-up sends */
export function unstickBeforeJump(target: Element | null | undefined): void {
  target
    ?.closest(".transcript")
    ?.dispatchEvent(new WheelEvent("wheel", { deltaY: -1, bubbles: true }));
}
