import typescript from "highlight.js/lib/languages/typescript";
import javascript from "highlight.js/lib/languages/javascript";
import json from "highlight.js/lib/languages/json";
import rust from "highlight.js/lib/languages/rust";
import python from "highlight.js/lib/languages/python";
import go from "highlight.js/lib/languages/go";
import bash from "highlight.js/lib/languages/bash";
import shell from "highlight.js/lib/languages/shell";
import sql from "highlight.js/lib/languages/sql";
import yaml from "highlight.js/lib/languages/yaml";
import ini from "highlight.js/lib/languages/ini";
import xml from "highlight.js/lib/languages/xml";
import css from "highlight.js/lib/languages/css";
import diff from "highlight.js/lib/languages/diff";
import markdown from "highlight.js/lib/languages/markdown";
import { createLowlight } from "lowlight";

import type { CodeLine, CodeSpan } from "../parse/markdown-tree.ts";

type HighlightRoot = ReturnType<ReturnType<typeof createLowlight>["highlight"]>;

type HighlightNode = HighlightRoot["children"][number];

/* only these grammars ship in the worker */
const LANGUAGES = {
  typescript,
  javascript,
  json,
  rust,
  python,
  go,
  bash,
  shell,
  sql,
  yaml,
  ini,
  xml,
  css,
  diff,
  markdown,
};

/* larger code stays plain to bound worker time */
export const HIGHLIGHT_LIMIT_CHARS = 100_000;

const TONE = /^hljs-[a-z_-]+$/;

function createSubsetLowlight(): ReturnType<typeof createLowlight> {
  const lowlight = createLowlight();

  for (const [name, grammar] of Object.entries(LANGUAGES)) {
    lowlight.register(name, grammar);
  }

  return lowlight;
}

const lowlight = createSubsetLowlight();

function toneOf(node: Extract<HighlightNode, { type: "element" }>): string | null {
  const names = node.properties["className"];
  const first = Array.isArray(names) ? names[0] : undefined;

  return typeof first === "string" && TONE.test(first) ? first : null;
}

/* innermost tone wins; spans split at newlines */
function flatten(nodes: readonly HighlightNode[], tone: string | null, lines: CodeLine[]): void {
  for (const node of nodes) {
    if (node.type === "text") {
      pushText(lines, node.value, tone);
    } else if (node.type === "element") {
      flatten(node.children, toneOf(node) ?? tone, lines);
    }
  }
}

function pushText(lines: CodeLine[], text: string, tone: string | null): void {
  text.split("\n").forEach((part, index) => {
    if (index > 0) {
      lines.push([]);
    }

    if (part.length > 0) {
      const span: CodeSpan = { tone, text: part };

      lines.at(-1)?.push(span);
    }
  });
}

export function plainLines(code: string): CodeLine[] {
  const lines: CodeLine[] = [[]];

  pushText(lines, code, null);

  return lines;
}

export function knownLanguage(language: string | null): string | null {
  const name = language?.trim().toLowerCase() ?? "";

  return name.length > 0 && lowlight.registered(name) ? name : null;
}

export function highlightLines(
  code: string,
  language: string | null,
  limit = HIGHLIGHT_LIMIT_CHARS,
): CodeLine[] {
  const known = knownLanguage(language);

  if (known === null || code.length > limit) {
    return plainLines(code);
  }

  const lines: CodeLine[] = [[]];

  flatten(lowlight.highlight(known, code).children, null, lines);

  return lines;
}
