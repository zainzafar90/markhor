import { cpus, loadavg } from "node:os";

/* over this a build or another run is probably sharing the cores */
export const NOISY_LOAD_PER_CORE = 0.5;

export type LoadReading = { oneMinute: number; cores: number; noisy: boolean };

/* unreadable load or cores is noisy: an unknown machine is not an idle one */
export function loadReading(oneMinute: number, cores: number): LoadReading {
  const known = Number.isFinite(oneMinute) && cores > 0;

  return {
    oneMinute,
    cores,
    noisy: !known || oneMinute / cores > NOISY_LOAD_PER_CORE,
  };
}

export function readLoad(): LoadReading {
  return loadReading(loadavg()[0] ?? Number.NaN, cpus().length);
}

export function loadLines(load: LoadReading): string[] {
  const line = `- Load average at start: ${load.oneMinute.toFixed(2)} on ${load.cores} cores`;

  if (!load.noisy) {
    return [line];
  }

  return [
    line,
    `- NOISY RUN: load per core is over ${NOISY_LOAD_PER_CORE}; timing gates can swing 3-20x. Rerun on an idle machine before trusting a fail.`,
  ];
}
