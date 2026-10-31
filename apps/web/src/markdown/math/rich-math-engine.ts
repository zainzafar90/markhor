import temml from "temml";

import { parseMathml, type MathNode } from "./rich-mathml-tree.ts";

export type MathResult = { kind: "ok"; root: MathNode } | { kind: "invalid"; message: string };

const MAX_MESSAGE = 160;

/* loops fail instead of spinning */
const MAX_EXPAND = 1_000;

/* em and pt ceilings for any size a formula asks for */
const MAX_SIZE: [number, number] = [50, 500];

function shortMessage(message: string): string {
  const first = message.split("\n")[0]?.trim() ?? "";

  return first.slice(0, MAX_MESSAGE) || "the formula did not parse";
}

/* trust off: no links or includes */
function markup(tex: string, display: boolean): string {
  return temml.renderToString(tex, {
    displayMode: display,
    throwOnError: true,
    trust: false,
    strict: false,
    maxExpand: MAX_EXPAND,
    maxSize: MAX_SIZE,
  });
}

export function renderTex(tex: string, display: boolean): MathResult {
  let html: string;

  try {
    html = markup(tex, display);
  } catch (error) {
    if (error instanceof Error && error.name === "ParseError") {
      return { kind: "invalid", message: shortMessage(error.message) };
    }

    if (error instanceof RangeError) {
      return { kind: "invalid", message: "the formula is nested too deeply" };
    }

    throw error;
  }

  const tree = parseMathml(html);

  if (tree.kind === "invalid") {
    return { kind: "invalid", message: `the formula drew something unsafe: ${tree.reason}` };
  }

  return { kind: "ok", root: tree.root };
}
