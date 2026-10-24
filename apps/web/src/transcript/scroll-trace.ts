export function scrollTrace(node: HTMLDivElement): Promise<object> {
  return new Promise((resolve) => {
    const intervals: number[] = [];
    const started = performance.now();
    let previous = started;
    function frame(now: number) {
      intervals.push(now - previous);
      previous = now;
      node.scrollTop =
        (node.scrollHeight - node.clientHeight) * (0.5 + Math.sin((now - started) / 450) * 0.45);
      if (now - started < 3000) {
        requestAnimationFrame(frame);
        return;
      }
      const sorted = intervals.toSorted((a, b) => a - b);
      resolve({
        scope: "RAF scroll cadence; not compositor FPS",
        durationMs: now - started,
        frames: intervals.length,
        frameP50Ms: sorted[Math.floor(sorted.length * 0.5)],
        frameP95Ms: sorted[Math.floor(sorted.length * 0.95)],
        framesOver50Ms: intervals.filter((value) => value > 50).length,
        intervalsMs: intervals.map((value) => Math.round(value * 100) / 100),
      });
    }
    requestAnimationFrame(frame);
  });
}
