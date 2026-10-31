const FENCE_OPEN = /^ {0,3}(`{3,}|~{3,})/;

export function fenceAt(source: string, at: number): string | null {
  return FENCE_OPEN.exec(source.slice(at, at + 200))?.[1] ?? null;
}

export function codeSpanEnd(source: string, from: number, length: number): number {
  let at = from + length;

  while (at < source.length) {
    const next = source.indexOf("`", at);

    if (next === -1) {
      return -1;
    }

    let run = 0;

    while (source.charAt(next + run) === "`") {
      run += 1;
    }

    if (run === length) {
      return next + run;
    }

    at = next + run;
  }

  return -1;
}

export function fenceEnd(source: string, start: number, fence: string): number {
  const closer = new RegExp(`^ {0,3}${fence.charAt(0)}{${fence.length},}[ \\t]*$`);
  let line = source.indexOf("\n", start);

  while (line !== -1) {
    const next = source.indexOf("\n", line + 1);
    const text = source.slice(line + 1, next === -1 ? source.length : next);

    if (closer.test(text)) {
      return next === -1 ? source.length : next;
    }

    line = next;
  }

  return source.length;
}

export function backtickRun(source: string, at: number): number {
  let run = 0;

  while (source.charAt(at + run) === "`") {
    run += 1;
  }

  return run;
}
