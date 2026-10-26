import type { FrameUrl } from "../preview/preview-frame-url.ts";

const MOCK_ENVIRONMENT = "mock-";

const PAGE = `<!doctype html><meta charset="utf-8"><title>Demo preview</title>
<style>body{font:16px system-ui;margin:0;display:grid;place-items:center;min-height:100vh;
background:#10151c;color:#e8edf2}main{text-align:center;padding:24px}h1{margin:0 0 8px}
p{margin:0;opacity:.7}</style>
<main><h1>Demo dev server</h1><p>This page stands in for a real dev server in mock mode.</p></main>`;

/* dev only: the mock has no gateway, so the frame shows a built-in page */
export function mockFrameUrl(environmentKey: string): FrameUrl | null {
  if (!environmentKey.startsWith(MOCK_ENVIRONMENT)) {
    return null;
  }

  return { kind: "ok", url: `data:text/html;charset=utf-8,${encodeURIComponent(PAGE)}` };
}
