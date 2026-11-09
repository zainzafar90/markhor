export type ShareTheme = {
  bg: string;
  raised: string;
  subtle: string;
  border: string;
  text: string;
  muted: string;
  accent: string;
  warn: string;
  code: string;
};

/* system fonts only: no remote loads */
export function shareStyle(theme: ShareTheme): string {
  return `:root {
  --bg: ${theme.bg};
  --raised: ${theme.raised};
  --subtle: ${theme.subtle};
  --border: ${theme.border};
  --text: ${theme.text};
  --muted: ${theme.muted};
  --accent: ${theme.accent};
  --warn: ${theme.warn};
  --code: ${theme.code};
}
* { box-sizing: border-box; }
body { margin: 0; background: var(--bg); color: var(--text); font: 15px/1.6 ui-sans-serif, system-ui, sans-serif; }
main { max-width: 760px; margin: 0 auto; padding: 32px 20px 64px; }
h1 { font-size: 22px; margin: 0 0 24px; }
h2 { font-size: 13px; letter-spacing: 0.07em; text-transform: uppercase; color: var(--muted); margin: 28px 0 8px; }
h3, h4, h5, h6 { margin: 18px 0 6px; }
.user { white-space: pre-wrap; background: var(--raised); border: 1px solid var(--border); border-radius: 8px; padding: 10px 14px; }
.agent { color: var(--muted); font-size: 13px; margin: 16px 0 6px; }
.tool { color: var(--muted); font-size: 13px; margin: 2px 0; }
.notice { color: var(--muted); font-style: italic; }
.attached { color: var(--muted); font-size: 13px; }
figure { margin: 8px 0; }
img { max-width: 100%; height: auto; border-radius: 6px; }
a { color: var(--accent); }
code { font: 13px/1.5 ui-monospace, Menlo, monospace; background: var(--subtle); border-radius: 4px; padding: 1px 4px; }
pre { background: var(--code); border: 1px solid var(--border); border-radius: 8px; padding: 10px 14px; overflow-x: auto; margin: 8px 0; }
pre code { background: none; padding: 0; white-space: pre; }
pre.output { font: 12px/1.5 ui-monospace, Menlo, monospace; color: var(--muted); max-height: 320px; }
blockquote { margin: 8px 0; padding-left: 14px; border-left: 2px solid var(--border); color: var(--muted); }
details { margin: 8px 0; color: var(--muted); }
table { border-collapse: collapse; margin: 8px 0; }
th, td { border: 1px solid var(--border); padding: 4px 10px; }
.a-left { text-align: left; }
.a-right { text-align: right; }
.a-center { text-align: center; }
.callout { border: 1px solid var(--border); border-radius: 8px; padding: 4px 14px; margin: 8px 0; }
mark.hidden { background: var(--warn); color: var(--bg); border-radius: 3px; padding: 0 3px; }
hr { border: 0; border-top: 1px solid var(--border); }
`;
}
