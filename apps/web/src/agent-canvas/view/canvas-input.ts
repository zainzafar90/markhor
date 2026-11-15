export type Intent =
  | { kind: "pan"; dx: number; dy: number }
  | { kind: "zoom"; factor: number }
  | { kind: "step"; direction: 1 | -1 }
  | { kind: "fit" };

export const KEY_PAN = 80;

const LINE_PX = 16;
const ZOOM_PER_PX = 0.01;
const MAX_DELTA = 40;

type WheelFacts = {
  deltaX: number;
  deltaY: number;
  deltaMode: number;
  ctrlKey: boolean;
  metaKey: boolean;
};

function pixels(delta: number, mode: number): number {
  return mode === 1 ? delta * LINE_PX : delta;
}

/* Ctrl or Cmd zooms; so does a trackpad pinch, which sends Ctrl */
export function wheelIntent(wheel: WheelFacts): Intent {
  const dx = pixels(wheel.deltaX, wheel.deltaMode);
  const dy = pixels(wheel.deltaY, wheel.deltaMode);

  if (wheel.ctrlKey || wheel.metaKey) {
    const clipped = Math.max(-MAX_DELTA, Math.min(MAX_DELTA, dy));

    return { kind: "zoom", factor: Math.exp(-clipped * ZOOM_PER_PX) };
  }

  return { kind: "pan", dx: -dx, dy: -dy };
}

const PANS: Record<string, [number, number]> = {
  ArrowLeft: [KEY_PAN, 0],
  ArrowRight: [-KEY_PAN, 0],
  ArrowUp: [0, KEY_PAN],
  ArrowDown: [0, -KEY_PAN],
};

/* arrows pan, + and - zoom, 0 fits */
export function keyIntent(key: string): Intent | null {
  const pan = PANS[key];

  if (pan !== undefined) {
    return { kind: "pan", dx: pan[0], dy: pan[1] };
  }

  if (key === "+" || key === "=") {
    return { kind: "step", direction: 1 };
  }

  if (key === "-" || key === "_") {
    return { kind: "step", direction: -1 };
  }

  return key === "0" ? { kind: "fit" } : null;
}
