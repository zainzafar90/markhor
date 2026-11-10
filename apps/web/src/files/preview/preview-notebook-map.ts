export type NotebookOutput = { kind: "text"; text: string } | { kind: "image"; src: string };

export type NotebookCell = {
  kind: "markdown" | "code" | "raw";
  source: string;
  count: number | null;
  outputs: NotebookOutput[];
};

export type Notebook = { cells: NotebookCell[]; moreCells: number };

export type NotebookResult =
  | { kind: "ok"; notebook: Notebook }
  | { kind: "error"; message: string };

export const MAX_CELLS = 300;
export const MAX_OUTPUT_CHARS = 20_000;
const MAX_IMAGE_CHARS = 2_000_000;
const ANSI = new RegExp(`${String.fromCharCode(27)}\\[[0-9;]*[A-Za-z]`, "g");
const BASE64 = /^[A-Za-z0-9+/]+={0,2}$/;
const IMAGE_TYPES = ["image/png", "image/jpeg"] as const;
const TEXT_TYPES = ["text/plain", "text/markdown", "text/latex", "text/html"] as const;

type Json = Record<string, unknown>;

function isObject(value: unknown): value is Json {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/* notebook text fields are a string or lines */
export function joined(value: unknown): string {
  if (typeof value === "string") {
    return value;
  }

  return Array.isArray(value) ? value.filter((part) => typeof part === "string").join("") : "";
}

function clip(text: string): string {
  return text.length > MAX_OUTPUT_CHARS ? `${text.slice(0, MAX_OUTPUT_CHARS)}\n… output cut` : text;
}

function imageOutput(data: Json): NotebookOutput | null {
  for (const type of IMAGE_TYPES) {
    const base64 = joined(data[type]).replace(/\s/g, "");

    if (base64 !== "" && base64.length <= MAX_IMAGE_CHARS && BASE64.test(base64)) {
      return { kind: "image", src: `data:${type};base64,${base64}` };
    }
  }

  return null;
}

/* html shows as text, never markup */
function bundleOutput(data: Json): NotebookOutput | null {
  const image = imageOutput(data);

  if (image !== null) {
    return image;
  }

  for (const type of TEXT_TYPES) {
    if (data[type] !== undefined) {
      return { kind: "text", text: clip(joined(data[type])) };
    }
  }

  const first = Object.keys(data)[0];

  return first === undefined ? null : { kind: "text", text: `[${first} output not shown]` };
}

function mapOutput(raw: unknown): NotebookOutput | null {
  if (!isObject(raw)) {
    return null;
  }

  if (raw.output_type === "stream") {
    return { kind: "text", text: clip(joined(raw.text)) };
  }

  if (raw.output_type === "error") {
    const trace = joined(raw.traceback ?? []).replace(ANSI, "");
    const head = `${joined(raw.ename)}: ${joined(raw.evalue)}`;

    return { kind: "text", text: clip(trace === "" ? head : trace) };
  }

  return isObject(raw.data) ? bundleOutput(raw.data) : null;
}

function mapCell(raw: unknown): NotebookCell | null {
  if (!isObject(raw)) {
    return null;
  }

  const kind = raw.cell_type === "markdown" || raw.cell_type === "code" ? raw.cell_type : "raw";
  const outputs = Array.isArray(raw.outputs) ? raw.outputs.map(mapOutput) : [];
  const count = typeof raw.execution_count === "number" ? raw.execution_count : null;

  return {
    kind,
    source: joined(raw.source),
    count,
    outputs: outputs.filter((output): output is NotebookOutput => output !== null),
  };
}

export function mapNotebook(text: string): NotebookResult {
  let parsed: unknown;

  try {
    parsed = JSON.parse(text);
  } catch {
    return { kind: "error", message: "This notebook is not valid JSON." };
  }

  if (!isObject(parsed) || !Array.isArray(parsed.cells)) {
    return { kind: "error", message: "This file has no notebook cells." };
  }

  const cells = parsed.cells
    .slice(0, MAX_CELLS)
    .map(mapCell)
    .filter((cell): cell is NotebookCell => cell !== null);

  return {
    kind: "ok",
    notebook: { cells, moreCells: Math.max(0, parsed.cells.length - MAX_CELLS) },
  };
}
