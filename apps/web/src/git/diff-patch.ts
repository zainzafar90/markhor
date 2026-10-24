export type PatchLineKind = "hunk" | "add" | "del" | "context" | "meta";

/* numbers are null where a side has no line */
export type PatchLine = {
  kind: PatchLineKind;
  text: string;
  oldNo: number | null;
  newNo: number | null;
};

const HUNK = /^@@ -(\d+)(?:,\d+)? \+(\d+)(?:,\d+)? @@/;

function kindOf(line: string): PatchLineKind {
  if (line.startsWith("@@")) {
    return "hunk";
  }

  if (line.startsWith("+")) {
    return "add";
  }

  if (line.startsWith("-")) {
    return "del";
  }

  return line.startsWith("\\") ? "meta" : "context";
}

/* unified patch text to numbered lines; never HTML */
export function patchLines(text: string): PatchLine[] {
  const lines = text.endsWith("\n") ? text.slice(0, -1).split("\n") : text.split("\n");
  let oldNo = 0;
  let newNo = 0;

  return lines.map((line): PatchLine => {
    const kind = kindOf(line);

    if (kind === "hunk") {
      const match = HUNK.exec(line);

      oldNo = Number(match?.[1] ?? 0);
      newNo = Number(match?.[2] ?? 0);
      return { kind, text: line, oldNo: null, newNo: null };
    }

    if (kind === "meta") {
      return { kind, text: line, oldNo: null, newNo: null };
    }

    const body = line.slice(1);

    if (kind === "add") {
      return { kind, text: body, oldNo: null, newNo: newNo++ };
    }

    if (kind === "del") {
      return { kind, text: body, oldNo: oldNo++, newNo: null };
    }

    return { kind, text: body, oldNo: oldNo++, newNo: newNo++ };
  });
}
