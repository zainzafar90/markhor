import type { FileSource } from "../contract/workspace/folder-files-contract.ts";

const TAIL_CHARS = 10;

const WHOLE_BELOW = 18;

/* the tail stays visible when the head is cut with an ellipsis */
export function splitName(name: string): { head: string; tail: string } {
  if (name.length <= WHOLE_BELOW) {
    return { head: name, tail: "" };
  }

  return { head: name.slice(0, -TAIL_CHARS), tail: name.slice(-TAIL_CHARS) };
}

export type TreeNotes = {
  /* the list was cut at the cap */
  cut: string | null;
  /* what a walk leaves out, outside git */
  walk: string | null;
  age: string;
};

function ageWords(updatedAt: number, timeZone: string | undefined): string {
  if (updatedAt === 0) {
    return "";
  }

  const clock = new Intl.DateTimeFormat("en-GB", {
    hour: "2-digit",
    minute: "2-digit",
    hour12: false,
    timeZone,
  }).format(updatedAt);

  return `Updated ${clock}`;
}

export function treeNotes(input: {
  truncated: boolean;
  count: number;
  source: FileSource | null;
  /* ms since the epoch; 0 before the first load */
  updatedAt: number;
  timeZone?: string;
}): TreeNotes {
  return {
    cut: input.truncated
      ? `Showing ${input.count.toLocaleString("en-US")} files. Search finds the rest.`
      : null,
    walk:
      input.source === "walk"
        ? "This is not a git folder, so dot files, node_modules and build folders are left out."
        : null,
    age: ageWords(input.updatedAt, input.timeZone),
  };
}
