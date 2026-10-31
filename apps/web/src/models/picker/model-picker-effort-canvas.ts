import { fillEndAt, parseRgb, type Particle, type Rgb } from "./model-picker-effort-heat.ts";

export type Stage = { width: number; height: number; knobX: number; colour: Rgb };

const FALLBACK: Rgb = [92, 224, 192];
const EMBER: Rgb = [255, 170, 70];

export function measureStage(canvas: HTMLCanvasElement): Stage | null {
  const box = canvas.getBoundingClientRect();

  if (box.width === 0 || box.height === 0) {
    return null;
  }

  const scale = window.devicePixelRatio || 1;
  const pixelWidth = Math.round(box.width * scale);

  if (canvas.width !== pixelWidth) {
    canvas.width = pixelWidth;
    canvas.height = Math.round(box.height * scale);
  }

  const knob = canvas.parentElement
    ?.querySelector(".model-pop-slider-thumb")
    ?.getBoundingClientRect();

  return {
    width: box.width,
    height: box.height,
    knobX: knob ? knob.left + knob.width / 2 - box.left : 0,
    colour: parseRgb(getComputedStyle(canvas).color) ?? FALLBACK,
  };
}

/* white at the nozzle, neon in the jet, embers at the tail */
function flameColour(particle: Particle): Rgb {
  if (particle.life > 0.84) {
    return [255, 255, 255];
  }

  return particle.life < 0.34 && particle.weight >= 1 ? EMBER : particle.rgb;
}

function drawFlame(ctx: CanvasRenderingContext2D, particle: Particle): void {
  const grow = 0.4 + 0.6 * particle.life;

  ctx.fillStyle = `rgba(${flameColour(particle).join(",")},${0.24 * particle.life * particle.weight})`;
  ctx.beginPath();
  ctx.ellipse(
    particle.x,
    particle.y,
    particle.size * 2.2 * grow,
    particle.size * grow,
    0,
    0,
    Math.PI * 2,
  );
  ctx.fill();
}

function drawStreak(ctx: CanvasRenderingContext2D, particle: Particle): void {
  ctx.fillStyle = `rgba(255,255,255,${0.45 * particle.life * particle.weight})`;
  ctx.fillRect(particle.x, particle.y, particle.size, 1.5);
}

export function drawHeat(
  ctx: CanvasRenderingContext2D,
  stage: Stage,
  particles: readonly Particle[],
): void {
  const scale = ctx.canvas.width / stage.width;

  ctx.setTransform(scale, 0, 0, scale, 0, 0);
  ctx.clearRect(0, 0, stage.width, stage.height);
  ctx.save();
  ctx.beginPath();
  ctx.roundRect(0, 0, fillEndAt(stage.knobX), stage.height, stage.height / 2);
  ctx.clip();
  ctx.globalCompositeOperation = "lighter";
  particles.filter((particle) => particle.kind === "flame").forEach((each) => drawFlame(ctx, each));
  ctx.globalCompositeOperation = "source-over";
  particles
    .filter((particle) => particle.kind === "streak")
    .forEach((each) => drawStreak(ctx, each));
  ctx.restore();
}

export function clearHeat(ctx: CanvasRenderingContext2D): void {
  ctx.setTransform(1, 0, 0, 1, 0, 0);
  ctx.clearRect(0, 0, ctx.canvas.width, ctx.canvas.height);
}

const KICK: Keyframe[] = [
  { translate: "0 0" },
  { translate: "3px 0", offset: 0.3 },
  { translate: "-2px 0", offset: 0.6 },
  { translate: "0 0" },
];

const RUMBLE: Keyframe[] = [
  { translate: "0 0" },
  { translate: "0.8px 0.4px", offset: 0.3 },
  { translate: "-0.8px -0.4px", offset: 0.6 },
  { translate: "0 0" },
];

/* web animations leave the popover's placement alone */
export function rumblePanel(from: Element): Animation | null {
  const panel = from.closest(".model-pop");

  if (panel === null) {
    return null;
  }

  panel.animate(KICK, { duration: 350, easing: "ease-out" });

  return panel.animate(RUMBLE, { duration: 180, delay: 350, iterations: Infinity });
}
