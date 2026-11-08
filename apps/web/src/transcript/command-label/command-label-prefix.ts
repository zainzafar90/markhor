/* ported from T3 Code (MIT): packages/client-runtime/src/work-log/commandLabel.ts */
import { readWord, skipSpace } from "./command-label-words.ts";

const MAX_SEGMENTS = 64;
const SETUP = new Set(["cd", "pushd", "popd", "source", "unset", "export"]);
const POWERSHELL_SETUP = new Set(["set-location", "push-location", "pop-location"]);
const ASSIGNMENT = /^[A-Za-z_][A-Za-z0-9_]*\+?=/u;
const LEADING_COMMENTS = /^(?:\s*#[^\n]*(?:\n|$))+/u;

const WRAPPER_FLAGS: Record<string, ReadonlySet<string>> = {
  env: new Set(["-0", "--null", "-i", "--ignore-environment", "--debug", "-v"]),
  sudo: new Set(["-A", "--askpass", "-b", "--background", "-E", "-H", "-i", "-n", "-S"]),
};
const WRAPPER_VALUED: Record<string, ReadonlySet<string>> = {
  env: new Set(["-C", "--chdir", "-S", "--split-string", "-u", "--unset"]),
  sudo: new Set(["-C", "--close-from", "-D", "--chdir", "-g", "--group", "-u", "--user"]),
};

function withoutComments(text: string): string {
  return text.replace(LEADING_COMMENTS, "").trimStart();
}

type Cut = { head: string; rest: string };

/* quotes, $( ) and ${ } hide separators */
function cutFirstSegment(text: string): Cut | null {
  let quote: string | null = null;
  let depth = 0;

  for (let index = 0; index < text.length; index += 1) {
    const char = text.charAt(index);
    const pair = text.slice(index, index + 2);

    if (char === "\\" && quote !== "'") {
      index += 1;
    } else if (quote !== null) {
      quote = char === quote ? null : quote;
    } else if (char === '"' || char === "'") {
      quote = char;
    } else if (pair === "$(" || pair === "${" || char === "(") {
      depth += 1;
      index += pair === "$(" || pair === "${" ? 1 : 0;
    } else if ((char === ")" || char === "}") && depth > 0) {
      depth -= 1;
    } else if (depth === 0 && (pair === "&&" || char === ";" || char === "\n")) {
      const length = pair === "&&" ? 2 : 1;

      return { head: text.slice(0, index), rest: text.slice(index + length) };
    }
  }

  return null;
}

function isSetup(segment: string): boolean {
  const word = readWord(segment, skipSpace(segment, 0))?.value ?? "";

  return SETUP.has(word) || POWERSHELL_SETUP.has(word.toLowerCase());
}

/* setup-only scripts keep their text */
export function withoutSetup(command: string): string {
  let current = withoutComments(command);

  for (let count = 0; count < MAX_SEGMENTS; count += 1) {
    const cut = cutFirstSegment(current);
    const rest = cut === null ? "" : withoutComments(cut.rest);

    if (cut === null || rest === "" || !isSetup(cut.head)) {
      return current === "" ? command : current;
    }

    current = rest;
  }

  return command;
}

function afterOptions(text: string, start: number, wrapper: string): number | null {
  let index = start;

  for (;;) {
    const word = readWord(text, skipSpace(text, index));

    if (word === null || word.value === "") {
      return null;
    }

    if (WRAPPER_VALUED[wrapper]?.has(word.value)) {
      const value = readWord(text, skipSpace(text, word.end));

      index = value === null ? text.length : value.end;
    } else if (WRAPPER_FLAGS[wrapper]?.has(word.value) || ASSIGNMENT.test(word.value)) {
      index = word.end;
    } else {
      return word.value === "--" ? word.end : index;
    }
  }
}

/* wrapper-only commands keep their text */
export function withoutWrappers(command: string): string {
  let index = skipSpace(command, 0);

  for (;;) {
    const word = readWord(command, index);

    if (word === null || word.value === "") {
      break;
    }

    const wrapper = word.value === "env" || word.value === "sudo" ? word.value : null;
    const next = wrapper === null ? word.end : afterOptions(command, word.end, wrapper);

    if (wrapper === null && !ASSIGNMENT.test(word.value)) {
      break;
    }

    if (next === null) {
      return command;
    }

    index = skipSpace(command, next);
  }

  const rest = command.slice(index);

  return rest === "" ? command : rest;
}
