interface ReadSample {
  fixture: string;
  bytes: number;
  durationMs: number;
}
const measurements = {
  reads: [] as ReadSample[],
  switches: [] as { fixture: string; durationMs: number }[],
  started: performance.now(),
};

export function beginSwitch() {
  measurements.started = performance.now();
}

export function recordRead(fixture: string, bytes: number, durationMs: number) {
  measurements.reads = [...measurements.reads.slice(-29), { fixture, bytes, durationMs }];
}

export function recordStable(fixture: string) {
  requestAnimationFrame(() =>
    requestAnimationFrame(() => {
      measurements.switches = [
        ...measurements.switches.slice(-29),
        { fixture, durationMs: performance.now() - measurements.started },
      ];
    }),
  );
}

export function baselineSnapshot() {
  return {
    browser: navigator.userAgent,
    viewport: { width: innerWidth, height: innerHeight, dpr: devicePixelRatio },
    ...measurements,
    resources: performance
      .getEntriesByType("resource")
      .filter((entry) => entry.name.includes("/fixture/"))
      .map((entry) => {
        const resource = entry as PerformanceResourceTiming;
        return {
          path: new URL(resource.name).pathname + new URL(resource.name).search,
          bytes: resource.decodedBodySize,
          durationMs: resource.duration,
        };
      }),
  };
}
