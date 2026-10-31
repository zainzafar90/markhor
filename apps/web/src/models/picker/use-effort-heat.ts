import { useEffect, useRef, type RefObject } from "react";

import { prefersReducedMotion } from "../../ui/use-reduced-motion.ts";
import { clearHeat, drawHeat, stageReader } from "./model-picker-effort-canvas.ts";
import {
  EFFORT_TRAVEL_MS,
  heatFor,
  stepParticles,
  type Particle,
} from "./model-picker-effort-heat.ts";

const FRAME_MS = 16;

type HeatTarget = { intensity: number; boostStartMs: number };

/* burns until cold and the last flame is out */
function runHeat(
  canvas: HTMLCanvasElement,
  ctx: CanvasRenderingContext2D,
  target: RefObject<HeatTarget>,
  onStop: () => void,
): () => void {
  const readStage = stageReader(canvas);
  let particles: Particle[] = [];
  let last = 0;
  let frame = 0;

  const tick = (now: number): void => {
    const stage = now - last < FRAME_MS ? undefined : readStage();

    frame = requestAnimationFrame(tick);

    if (!stage) {
      return;
    }

    const { intensity, boostStartMs } = target.current;

    last = now;
    particles = stepParticles(particles, {
      ...stage,
      intensity,
      nowMs: now,
      boostStartMs,
      random: Math.random,
    });
    drawHeat(ctx, stage, particles);

    if (intensity === 0 && particles.length === 0) {
      cancelAnimationFrame(frame);
      clearHeat(ctx);
      onStop();
    }
  };

  frame = requestAnimationFrame(tick);

  return () => {
    cancelAnimationFrame(frame);
    onStop();
  };
}

export function useEffortHeat(
  canvasRef: RefObject<HTMLCanvasElement | null>,
  effort: string,
): void {
  const intensity = heatFor(effort);
  const target = useRef<HeatTarget>({ intensity, boostStartMs: 0 });
  const stop = useRef<(() => void) | null>(null);

  useEffect(() => {
    const canvas = canvasRef.current;
    const ctx = canvas?.getContext("2d");

    target.current = { intensity, boostStartMs: performance.now() + EFFORT_TRAVEL_MS };

    if (!canvas || !ctx || intensity === 0 || stop.current !== null || prefersReducedMotion()) {
      return;
    }

    stop.current = runHeat(canvas, ctx, target, () => {
      stop.current = null;
    });
  }, [canvasRef, intensity]);

  useEffect(() => () => stop.current?.(), []);
}
