import { SLIDER_INSET } from "./model-picker-effort.ts";

export type Rgb = readonly [number, number, number];

export type ParticleKind = "flame" | "streak";

export type Particle = {
  kind: ParticleKind;
  x: number;
  y: number;
  vx: number;
  vy: number;
  life: number;
  decay: number;
  size: number;
  rgb: Rgb;
  weight: number;
};

export type HeatInput = {
  intensity: number;
  knobX: number;
  height: number;
  nowMs: number;
  boostStartMs: number;
  colour: Rgb;
  random: () => number;
};

const HIGH_HEAT = 0.33;
const LEVEL_INTENSITY: Record<string, number> = { medium: 0.08, high: HIGH_HEAT };

export const EFFORT_TRAVEL_MS = 200;

const DUST_BELOW = 0.15;
const DUST_FLAMES = 2;
const DUST_WEIGHT = 2.2;
const SURGE_SECONDS = 0.5;

/* above high climbs to the agent's top stop, whatever its name */
export function heatFor(effort: string, levels: readonly string[]): number {
  const from = levels.indexOf("high");
  const at = levels.indexOf(effort);
  const top = levels.length - 1;

  if (from < 0 || at <= from) {
    return LEVEL_INTENSITY[effort] ?? 0;
  }

  return HIGH_HEAT + ((1 - HIGH_HEAT) * (at - from)) / (top - from);
}

export function parseRgb(text: string): Rgb | null {
  const channels = text.match(/\d+(\.\d+)?/g);

  if (channels === null || channels.length < 3) {
    return null;
  }

  /* color(srgb …) channels run from 0 to 1 */
  const scale = text.startsWith("color(") ? 255 : 1;

  return [
    Math.round(Number(channels[0]) * scale),
    Math.round(Number(channels[1]) * scale),
    Math.round(Number(channels[2]) * scale),
  ];
}

export function surgeAt(nowMs: number, boostStartMs: number): number {
  const seconds = (nowMs - boostStartMs) / 1000;

  return seconds >= 0 && seconds < SURGE_SECONDS ? 1.7 - seconds * 1.4 : 1;
}

export function fillEndAt(knobX: number): number {
  return knobX + SLIDER_INSET;
}

/* low flame runs pale; max keeps full colour */
export function jetColour(colour: Rgb, intensity: number): Rgb {
  const toWhite = 1 - intensity;
  const lift = (channel: number): number => Math.round(channel + (255 - channel) * toWhite);

  return [lift(colour[0]), lift(colour[1]), lift(colour[2])];
}

export function isDust(intensity: number): boolean {
  return intensity > 0 && intensity < DUST_BELOW;
}

function advance(particle: Particle): Particle {
  return {
    ...particle,
    x: particle.x + particle.vx,
    y: particle.y + particle.vy,
    life: particle.life - particle.decay,
  };
}

function isVisible(particle: Particle): boolean {
  const reach = particle.kind === "streak" ? particle.size : 0;

  return particle.life > 0 && particle.x + reach > -40;
}

function wholeCount(expected: number, random: () => number): number {
  return Math.floor(expected) + (random() < expected % 1 ? 1 : 0);
}

function flame(input: HeatInput, surge: number): Particle {
  const { knobX, height, colour, intensity, random } = input;
  const trace = isDust(intensity);

  return {
    kind: "flame",
    x: knobX - (trace ? SLIDER_INSET : 4),
    y: height / 2 + (random() - 0.5) * (trace ? 14 : 12 * intensity),
    vx: -(6 + random() * 7) * surge * intensity,
    vy: (random() - 0.5) * 0.8 * intensity,
    life: 1,
    decay: 0.03 + random() * 0.02,
    size: (5 + random() * 5) * (0.5 + 0.5 * intensity) * (trace ? 0.55 : 1),
    rgb: jetColour(colour, intensity),
    weight: trace ? DUST_WEIGHT : intensity,
  };
}

function streak(input: HeatInput): Particle {
  const { knobX, height, intensity, random } = input;

  return {
    kind: "streak",
    x: fillEndAt(knobX),
    y: 4 + random() * (height - 8),
    vx: -(10 + random() * 10) * intensity,
    vy: 0,
    life: 1,
    decay: 0.03,
    size: (20 + random() * 50) * (0.4 + 0.6 * intensity),
    rgb: [255, 255, 255],
    weight: intensity,
  };
}

function spawn(input: HeatInput): Particle[] {
  const { intensity, random } = input;

  if (intensity <= 0) {
    return [];
  }

  const surge = surgeAt(input.nowMs, input.boostStartMs);
  const perFrame = (isDust(intensity) ? DUST_FLAMES : 10) * surge * intensity;
  const flames = Array.from({ length: wholeCount(perFrame, random) }, () => flame(input, surge));
  const hasStreak = !isDust(intensity) && random() < 0.6 * intensity;

  return hasStreak ? [...flames, streak(input)] : flames;
}

export function stepParticles(particles: readonly Particle[], input: HeatInput): Particle[] {
  return [...particles.map(advance).filter(isVisible), ...spawn(input)];
}
