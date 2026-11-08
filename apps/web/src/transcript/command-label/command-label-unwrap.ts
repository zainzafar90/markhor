/* ported from T3 Code (MIT): packages/client-runtime/src/work-log/commandLabel.ts */
import { tokenize } from "./command-label-words.ts";

const SHELLS = new Set(["sh", "bash", "zsh", "dash", "ash", "ksh", "fish"]);
const POWERSHELLS = new Set(["powershell", "pwsh"]);
const OPTIONS_WITH_VALUE = new Set(["-o", "-O", "--rcfile", "--init-file"]);
const POWERSHELL_FLAGS = new Set(["-mta", "-nologo", "-noninteractive", "-noprofile", "-sta"]);
const POWERSHELL_VALUED = new Set([
  "-configurationname",
  "-executionpolicy",
  "-inputformat",
  "-outputformat",
  "-version",
  "-windowstyle",
  "-workingdirectory",
]);

function programOf(token: string | undefined): string {
  const name = token?.split(/[\\/]/u).at(-1) ?? "";

  return name.replace(/\.exe$/iu, "");
}

/* later words would be script arguments */
function shellScript(tokens: readonly string[]): string | null {
  for (let index = 1; index < tokens.length; index += 1) {
    const option = tokens[index] ?? "";

    if (option === "--" || !option.startsWith("-")) {
      return null;
    }

    if (OPTIONS_WITH_VALUE.has(option)) {
      index += 1;
    } else if (option === "--command" || /^-[a-zA-Z]*c[a-zA-Z]*$/u.test(option)) {
      return index === tokens.length - 2 ? (tokens[index + 1] ?? null) : null;
    }
  }

  return null;
}

/* powershell joins every word after -Command */
function powerShellScript(tokens: readonly string[]): string | null {
  for (let index = 1; index < tokens.length; index += 1) {
    const option = (tokens[index] ?? "").toLowerCase();

    if (POWERSHELL_VALUED.has(option)) {
      index += 1;
    } else if (option === "-c" || option === "-command") {
      return tokens.slice(index + 1).join(" ");
    } else if (!POWERSHELL_FLAGS.has(option)) {
      return null;
    }
  }

  return null;
}

function scriptOf(tokens: readonly string[]): string | null {
  const program = programOf(tokens[0]);

  if (SHELLS.has(program)) {
    return shellScript(tokens);
  }

  return POWERSHELLS.has(program.toLowerCase()) ? powerShellScript(tokens) : null;
}

/* null: not a shell launch */
export function unwrapShell(command: string): string | null {
  const tokens = tokenize(command);

  if (tokens === null || tokens.length === 0) {
    return null;
  }

  const script = scriptOf(tokens)?.trim() ?? "";

  return script === "" ? null : script;
}
