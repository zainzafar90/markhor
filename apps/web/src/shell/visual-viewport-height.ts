const UNZOOMED = 0.01;

/* iOS keeps the layout viewport under the keyboard */
export function keyboardVisibleHeightPx(
  visual: number,
  layout: number,
  scale: number,
): number | null {
  const pinchZoomed = Math.abs(scale - 1) > UNZOOMED;

  if (pinchZoomed || visual >= layout - 1) {
    return null;
  }

  return Math.round(visual);
}

/* sizes the app to what the keyboard leaves visible */
export function followVisualViewport(): void {
  const viewport = window.visualViewport;
  const root = document.documentElement;
  let applied: number | null = null;

  if (!viewport) {
    return;
  }

  const apply = (): void => {
    const height = keyboardVisibleHeightPx(viewport.height, window.innerHeight, viewport.scale);

    if (height !== null && window.scrollY !== 0) {
      window.scrollTo(0, 0);
    }

    if (height === applied) {
      return;
    }

    applied = height;

    if (height === null) {
      root.style.removeProperty("--app-height");
    } else {
      root.style.setProperty("--app-height", `${height}px`);
    }
  };

  viewport.addEventListener("resize", apply);
  viewport.addEventListener("scroll", apply);
}
