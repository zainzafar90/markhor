import type { KeyPaint } from "./page-probe.ts";

/* what the painted tab must show before the sample ends */
export type TreeReady =
  | { kind: "row"; title: string }
  | { kind: "query"; query: string }
  | { kind: "text"; path: string }
  | { kind: "image"; path: string };

export type TreeArm = { event: "click" | "input"; selector: string; ready: TreeReady };

declare global {
  interface Window {
    zenroTreePaint?: Promise<KeyPaint>;
    zenroTreeTimers?: number;
  }
}

/* runs in the page; must stay self-contained */
export function armTreePaint({ event, selector, ready }: TreeArm): void {
  const bench = window.zenroBench;

  if (!bench) {
    throw new Error("no bench probe");
  }

  const shown = (): boolean => {
    const view = document.querySelector(".file-tree-view-path")?.textContent;

    switch (ready.kind) {
      case "row": {
        return document.querySelector(`[role=treeitem] [title="${ready.title}"]`) !== null;
      }
      case "query": {
        return document.querySelector<HTMLElement>("[role=tree]")?.dataset["query"] === ready.query;
      }
      case "text": {
        return view === ready.path && document.querySelector(".file-viewer-code") !== null;
      }
      case "image": {
        const image = document.querySelector<HTMLImageElement>(".file-image-img");

        return view === ready.path && !!image && image.complete && image.naturalWidth > 0;
      }
    }
  };

  window.zenroTreePaint = new Promise((resolve, reject) => {
    const timer = setTimeout(() => reject(new Error(`tree wait timed out: ${ready.kind}`)), 15_000);
    const onEvent = (raised: Event): void => {
      const target = raised.target;

      if (!(target instanceof Element) || !target.closest(selector)) {
        return;
      }

      document.removeEventListener(event, onEvent, true);

      const start = raised.timeStamp;
      const dispatched = performance.now();
      let first: number | null = null;
      const frame = (worked: number): void => {
        void bench.paint().then((stamp) => {
          first ??= stamp.frameStart;

          if (!shown()) {
            frame(worked);
            return;
          }

          clearTimeout(timer);
          /* from the first frame, so the wait for vsync is not counted */
          resolve({ rawMs: stamp.end - start, alignedMs: worked + (stamp.end - first) });
        });
      };

      /* window bubble runs after React's root */
      window.addEventListener(
        event,
        () => queueMicrotask(() => frame(performance.now() - dispatched)),
        {
          once: true,
        },
      );
    };

    document.addEventListener(event, onEvent, true);
  });
}

export function treePaintResult(): Promise<KeyPaint> {
  const pending = window.zenroTreePaint;

  if (!pending) {
    return Promise.reject(new Error("no tree paint armed"));
  }

  return pending;
}

/* init script: counts timers whose stack names tree code */
export function watchTreeTimers(): void {
  window.zenroTreeTimers = 0;

  const count = (): void => {
    if (new Error().stack?.includes("file-tree")) {
      window.zenroTreeTimers = (window.zenroTreeTimers ?? 0) + 1;
    }
  };

  for (const name of ["setTimeout", "setInterval"]) {
    const native: unknown = Reflect.get(window, name);

    if (typeof native === "function") {
      Reflect.set(window, name, (...args: unknown[]): unknown => {
        count();

        return Reflect.apply(native, window, args);
      });
    }
  }
}

export function treeBuildMs(): number | null {
  const entries = performance.getEntriesByName("zenro:file-tree-build");

  return entries.at(-1)?.duration ?? null;
}
