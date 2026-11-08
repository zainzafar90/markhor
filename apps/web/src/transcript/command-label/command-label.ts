/* ported from T3 Code (MIT): packages/client-runtime/src/work-log/commandLabel.ts */
import { withoutSetup, withoutWrappers } from "./command-label-prefix.ts";
import { unwrapShell } from "./command-label-unwrap.ts";

const MAX_DEPTH = 8;

function isControl(code: number): boolean {
  const spacing = code === 9 || code === 10 || code === 13;

  return (code < 32 && !spacing) || code === 127;
}

/* escape bytes would render as invisible gaps */
export function withVisibleControlCharacters(text: string): string {
  return Array.from(text, (char) => {
    const code = char.charCodeAt(0);

    if (!isControl(code)) {
      return char;
    }

    return code === 127 ? "␡" : String.fromCharCode(0x2400 + code);
  }).join("");
}

function strip(command: string): string {
  return withoutWrappers(withoutSetup(unwrapShell(command) ?? command));
}

/* shell wrapper, cd prefix, env and sudo removed */
export function commandLabel(command: string): string {
  let current = command.trim();

  for (let depth = 0; depth < MAX_DEPTH; depth += 1) {
    const next = strip(current);

    if (next === current) {
      break;
    }

    current = next;
  }

  return withVisibleControlCharacters(current);
}
