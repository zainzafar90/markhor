const WRAPPED = /^(?:\S*\/)?(?:ba|z|da|k|a)?sh\s+(?:-[a-z]*c[a-z]*)\s+([\s\S]+)$/;

function unquote(text: string): string {
  const quote = text.charAt(0);

  if ((quote !== '"' && quote !== "'") || !text.endsWith(quote) || text.length < 2) {
    return text;
  }

  const inner = text.slice(1, -1);

  return quote === '"' ? inner.replace(/\\(["\\$`])/g, "$1") : inner;
}

/* the command a login shell wrapper runs; others pass through */
export function innerCommand(command: string): string {
  const match = WRAPPED.exec(command.trim());

  return match?.[1] === undefined ? command : unquote(match[1].trim());
}
