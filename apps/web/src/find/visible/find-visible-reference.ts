export function normalizeId(id: string): string {
  return id.trim().toLowerCase();
}

function backticksAt(line: string, from: number): number {
  let len = 0;

  while (line[from + len] === "`") {
    len += 1;
  }

  return len;
}

/* false inside code spans and after a backslash */
function liveMarks(line: string): boolean[] {
  const live = Array.from({ length: line.length }, () => true);
  let at = 0;

  while (at < line.length) {
    if (line[at] === "\\" && at + 1 < line.length) {
      live[at + 1] = false;
      at += 2;
    } else if (line[at] === "`") {
      const open = backticksAt(line, at);
      const end = closingRun(line, at + open, open);

      if (end === null) {
        at += open;
      } else {
        live.fill(false, at, end);
        at = end;
      }
    } else {
      at += 1;
    }
  }

  return live;
}

/* end of next backtick run of len */
function closingRun(line: string, from: number, len: number): number | null {
  let at = from;

  while (at < line.length) {
    const run = line[at] === "`" ? backticksAt(line, at) : 0;

    if (run === len) {
      return at + run;
    }

    at += Math.max(run, 1);
  }

  return null;
}

/* a paragraph's lines: a code span may cross them */
export function stripParagraph(lines: readonly string[], ids: ReadonlySet<string>): string[] {
  if (ids.size === 0) {
    return [...lines];
  }

  const live = liveMarks(lines.join(""));
  let from = 0;

  return lines.map((line) => {
    const part = live.slice(from, from + line.length);

    from += line.length;

    return stripLine(line, part, ids);
  });
}

/* [label][id] shows the label; undefined ids stay */
function stripLine(line: string, live: readonly boolean[], ids: ReadonlySet<string>): string {
  let out = "";
  let kept = 0;
  let at = 0;

  for (let found = line.indexOf("][", at); found >= 0; found = line.indexOf("][", at)) {
    if (!live[found] || !live[found + 1]) {
      at = found + 1;
      continue;
    }

    const start = found + 2;
    let end = start;

    while (end < line.length && !(live[end] && (line[end] === "[" || line[end] === "]"))) {
      end += 1;
    }

    at = start;

    if (line[end] === "]" && ids.has(normalizeId(line.slice(start, end)))) {
      out += line.slice(kept, found + 1);
      kept = end + 1;
      at = kept;
    }
  }

  return out + line.slice(kept);
}
