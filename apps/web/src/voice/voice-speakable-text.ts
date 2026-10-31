import type { MdInline } from "../markdown/parse/markdown-tree.ts";

const ADDRESS = /^[a-z][a-z0-9+.-]*:\/\//i;

const EDGE_PUNCTUATION = /^([("'`[]*)(.*?)([.,;:!?)"'`\]]*)$/s;

const EXTENSION = /\.[A-Za-z0-9]+$/;

const ROOTED = /^(?:\/|\.{1,2}\/|~\/)/;

/* a slash alone is not a path: and/or, 10/26 */
function isPath(core: string): boolean {
  return core.includes("/") && !ADDRESS.test(core) && (ROOTED.test(core) || EXTENSION.test(core));
}

function spokenWord(word: string): string {
  const [, open = "", core = "", close = ""] = EDGE_PUNCTUATION.exec(word) ?? [];

  if (ADDRESS.test(core)) {
    return `${open}a link${close}`;
  }

  if (!isPath(core)) {
    return word;
  }

  const name =
    core
      .split("/")
      .filter((part) => part !== "")
      .at(-1) ?? core;

  return `${open}${name}${close}`;
}

export function spokenText(text: string): string {
  return text.replace(/\S+/g, spokenWord);
}

function linkSpeech(children: readonly MdInline[]): string {
  const text = inlineSpeech(children);

  return ADDRESS.test(text.trim()) ? "a link" : text;
}

/* images read their description; math is only named */
export function inlineSpeech(children: readonly MdInline[]): string {
  return children
    .map((node): string => {
      switch (node.kind) {
        case "text":
        case "inline_code": {
          return spokenText(node.text);
        }
        case "emphasis":
        case "strong":
        case "delete":
        case "html_tag": {
          return inlineSpeech(node.children);
        }
        case "link": {
          return linkSpeech(node.children);
        }
        case "image":
        case "local_image":
        case "data_image": {
          return node.alt;
        }
        case "math": {
          return "a formula";
        }
        case "break": {
          return " ";
        }
        case "footnote_ref": {
          return "";
        }
      }
    })
    .join("");
}
