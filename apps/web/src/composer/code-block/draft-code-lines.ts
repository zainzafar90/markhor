import type { CodeLine } from "../../markdown/parse/markdown-tree.ts";

function plainLine(text: string): CodeLine {
  return text === "" ? [] : [{ text, tone: null }];
}

function lineText(line: CodeLine): string {
  return line.map((span) => span.text).join("");
}

/* output text always equals current text */
export function mergeStaleLines(previous: readonly CodeLine[] | null, current: string): CodeLine[] {
  return current.split("\n").map((text, at) => {
    const old = previous?.[at];

    return old !== undefined && lineText(old) === text ? old : plainLine(text);
  });
}

export type Coalescer<Item> = { request(item: Item): void; stop(): void };

/* one in flight, latest waits */
export function createCoalescer<Item, Result>(
  run: (item: Item) => Promise<Result>,
  deliver: (item: Item, result: Result) => void,
  fail: (cause: unknown) => void,
): Coalescer<Item> {
  let busy = false;
  let stopped = false;
  let waiting: Item | null = null;

  function send(item: Item): void {
    busy = true;
    run(item).then(
      (result) => {
        busy = false;

        if (stopped) {
          return;
        }

        deliver(item, result);

        if (waiting !== null) {
          const next = waiting;

          waiting = null;
          send(next);
        }
      },
      (cause) => {
        busy = false;
        waiting = null;

        if (!stopped) {
          fail(cause);
        }
      },
    );
  }

  return {
    request(item) {
      if (busy) {
        waiting = item;
      } else {
        send(item);
      }
    },
    stop() {
      stopped = true;
    },
  };
}
