const BRACKET_START = "\x1b[200~";
const BRACKET_END = "\x1b[201~";

function isKept(code: number): boolean {
  if (code === 0x09 || code === 0x0a) {
    return true;
  }

  return code >= 0x20 && code !== 0x7f && !(code >= 0x80 && code <= 0x9f);
}

/* controls could end a bracket or run keystrokes */
export function sanitizePaste(text: string): string {
  const lines = text.replaceAll("\r\n", "\n").replaceAll("\r", "\n");
  let kept = "";

  for (const char of lines) {
    if (isKept(char.codePointAt(0) ?? 0)) {
      kept += char;
    }
  }

  return kept.replaceAll("\n", "\r");
}

export function pasteText(text: string, bracketed: boolean): string {
  const clean = sanitizePaste(text);

  return bracketed ? `${BRACKET_START}${clean}${BRACKET_END}` : clean;
}
