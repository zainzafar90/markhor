/* the slice of mermaid the frame uses */
export type FrameMermaid = {
  initialize(config: object): void;
  render(id: string, text: string): Promise<{ svg: string }>;
};

export type FrameWindow = {
  parent: { postMessage(message: object, target: string): void };
  addEventListener(
    type: "message",
    listener: (event: { data: unknown; source: unknown }) => void,
  ): void;
};

/* serialised into the frame: no outer references allowed */
export function frameMain(mermaid: FrameMermaid, win: FrameWindow): void {
  const maxSvg = 2 * 1024 * 1024;

  function reply(message: object): void {
    win.parent.postMessage(message, "*");
  }

  function configure(dark: boolean, vars: object): void {
    mermaid.initialize({
      startOnLoad: false,
      securityLevel: "strict",
      theme: "base",
      darkMode: dark,
      themeVariables: vars,
      htmlLabels: false,
      flowchart: { useMaxWidth: false },
      fontFamily: "ui-sans-serif, system-ui, sans-serif",
      logLevel: "fatal",
      maxTextSize: 16384,
      maxEdges: 600,
    });
  }

  win.addEventListener("message", (event) => {
    const data = event.data;

    if (event.source !== win.parent || typeof data !== "object" || data === null) {
      return;
    }

    if (!("type" in data) || data.type !== "render" || !("id" in data) || !("source" in data)) {
      return;
    }

    const { id, source } = data;

    if (typeof id !== "number" || typeof source !== "string" || !("theme" in data)) {
      return;
    }

    const theme = data.theme;

    if (typeof theme !== "object" || theme === null || !("vars" in theme)) {
      return;
    }

    if (typeof theme.vars !== "object" || theme.vars === null) {
      return;
    }

    configure("dark" in theme && theme.dark === true, theme.vars);
    mermaid.render(`markhor-d${id}`, source).then(
      (drawn) => {
        if (new TextEncoder().encode(drawn.svg).length > maxSvg) {
          reply({ type: "failed", id, reason: "the drawing is over 2 MiB" });
        } else {
          reply({ type: "done", id, svg: drawn.svg });
        }
      },
      (error: unknown) => {
        const text = error instanceof Error ? error.message : String(error);
        const first = (text.split("\n")[0] ?? "").trim().slice(0, 160);

        reply({ type: "failed", id, reason: first || "the engine failed" });
      },
    );
  });

  reply({ type: "ready" });
}

/* nothing may leave the frame: Mermaid fetches image URLs while rendering */
function frameCsp(nonce: string): string {
  return [
    "default-src 'none'",
    `script-src 'nonce-${nonce}'`,
    "style-src 'unsafe-inline'",
    "img-src data:",
    "font-src data:",
    "form-action 'none'",
    "base-uri 'none'",
  ].join("; ");
}

/* engine loads by URL; frame code inline */
export function frameDocument(engineUrl: string, nonce: string): string {
  const url = new URL(engineUrl);
  const code = frameMain.toString();

  if (url.protocol !== "https:" && url.protocol !== "http:") {
    throw new Error(`diagram engine URL must be http(s): ${url.protocol}`);
  }

  if (!/^[A-Za-z0-9-]{8,}$/.test(nonce)) {
    throw new Error("diagram frame nonce must be plain letters, digits and dashes");
  }

  if (code.includes("</script")) {
    throw new Error("diagram frame code would close its own script tag");
  }

  const src = url.href.replaceAll("&", "&amp;");

  return (
    `<!doctype html><meta http-equiv="Content-Security-Policy" content="${frameCsp(nonce)}">` +
    `<meta charset="utf-8"><body>` +
    `<script nonce="${nonce}" src="${src}"></script>` +
    `<script nonce="${nonce}">window.mermaid ? (${code})(window.mermaid, window) : ` +
    `parent.postMessage({ type: "gone", reason: "the engine script did not load" }, "*")</script>`
  );
}
