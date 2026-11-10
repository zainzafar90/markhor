const PLAN_TOOL = "ExitPlanMode";

const CLIP_LINES = 20;
const CLIP_CHARS = 900;
const PREVIEW_LINES = 10;

type PlanSource =
  | { kind: "preview"; markdown: string; title?: string }
  | { kind: "blob"; blobId: string }
  | { kind: "cut"; markdown: string }
  | { kind: "none" };

export function isPlanToolName(name: string): boolean {
  return name === PLAN_TOOL;
}

export function isPlanBlock(block: { kind: string; name?: string } | undefined): boolean {
  return block?.kind === "tool" && block.name !== undefined && isPlanToolName(block.name);
}

export function readPlan(input: string): { markdown: string; title?: string } | null {
  let parsed: unknown;

  try {
    parsed = JSON.parse(input);
  } catch {
    return null;
  }

  if (typeof parsed !== "object" || parsed === null || !("plan" in parsed)) {
    return null;
  }

  const { plan } = parsed;
  const title = "title" in parsed && typeof parsed.title === "string" ? parsed.title.trim() : "";

  return typeof plan === "string" && plan.trim() !== ""
    ? { markdown: plan, ...(title === "" ? {} : { title }) }
    : null;
}

const CUT_PLAN = /"plan"\s*:\s*"((?:[^"\\]|\\.)*)/;

function decodeCut(raw: string): string | null {
  try {
    const text: unknown = JSON.parse(`"${raw}"`);

    return typeof text === "string" ? text : null;
  } catch {
    return null;
  }
}

/* text before the cut, half escape dropped */
export function readCutPlan(input: string): { markdown: string } | null {
  const raw = CUT_PLAN.exec(input)?.[1];

  if (raw === undefined) {
    return null;
  }

  const markdown = decodeCut(raw) ?? decodeCut(raw.replace(/\\u[0-9a-fA-F]{0,3}$/, ""));

  return markdown !== null && markdown.trim() !== "" ? { markdown } : null;
}

/* cut preview: stored input, else cut text */
export function planSource(block: {
  input_preview: string;
  input_blob_id: string | null;
}): PlanSource {
  const plan = readPlan(block.input_preview);

  if (plan !== null) {
    return { kind: "preview", ...plan };
  }

  if (block.input_blob_id !== null) {
    return { kind: "blob", blobId: block.input_blob_id };
  }

  const cut = readCutPlan(block.input_preview);

  return cut === null ? { kind: "none" } : { kind: "cut", markdown: cut.markdown };
}

export function planPreview(markdown: string): { text: string; clipped: boolean } {
  const lines = markdown.split("\n");
  const clipped = lines.length > CLIP_LINES || markdown.length > CLIP_CHARS;

  if (!clipped) {
    return { text: markdown, clipped };
  }

  return { text: lines.slice(0, PREVIEW_LINES).join("\n").slice(0, CLIP_CHARS), clipped };
}

/* the head already shows a leading heading */
export function planBody(markdown: string): string {
  const lines = markdown.split("\n");
  const first = lines.findIndex((line) => line.trim() !== "");
  const title = planTitle(markdown);

  if (first === -1 || title === null || !/^#{1,3}\s+\S/.test(lines[first] ?? "")) {
    return markdown;
  }

  return lines
    .slice(first + 1)
    .join("\n")
    .replace(/^\s*\n/, "");
}

export function planTitle(markdown: string): string | null {
  const heading = markdown.split("\n").find((line) => /^#{1,3}\s+\S/.test(line));

  return heading === undefined ? null : heading.replace(/^#+\s+/, "").trim();
}
