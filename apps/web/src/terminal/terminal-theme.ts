/* the subset of xterm's ITheme this app sets */
export type XtermColors = {
  background: string;
  foreground: string;
  cursor: string;
  cursorAccent: string;
  selectionBackground: string;
  black: string;
  red: string;
  green: string;
  yellow: string;
  blue: string;
  magenta: string;
  cyan: string;
  white: string;
  brightBlack: string;
};

/* resolve maps a theme token such as "bg" to a computed colour */
export function buildXtermTheme(resolve: (token: string) => string): XtermColors {
  return {
    background: resolve("bg"),
    foreground: resolve("text"),
    cursor: resolve("text"),
    cursorAccent: resolve("bg"),
    selectionBackground: resolve("selection"),
    black: resolve("bg-active"),
    red: resolve("tone-red"),
    green: resolve("tone-green"),
    yellow: resolve("tone-amber"),
    blue: resolve("tone-blue"),
    magenta: resolve("syntax-keyword"),
    cyan: resolve("syntax-type"),
    white: resolve("text-muted"),
    brightBlack: resolve("text-faint"),
  };
}

/* light-dark() only resolves on a real element */
export function readXtermTheme(host: HTMLElement): XtermColors {
  const probe = document.createElement("span");

  probe.hidden = true;
  host.append(probe);

  try {
    return buildXtermTheme((token) => {
      probe.style.color = `var(--${token})`;

      return getComputedStyle(probe).color;
    });
  } finally {
    probe.remove();
  }
}
