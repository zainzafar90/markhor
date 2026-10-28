import assert from "node:assert/strict";
import { test } from "node:test";

import {
  frameDocument,
  frameMain,
  type FrameMermaid,
  type FrameWindow,
} from "./rich-diagram-frame.ts";

type Listener = (event: { data: unknown; source: unknown }) => void;

function setup(render: FrameMermaid["render"]) {
  const sent: unknown[] = [];
  const configs: unknown[] = [];
  const box: { listener: Listener | null } = { listener: null };
  const parent = { postMessage: (message: object) => sent.push(message) };
  const win: FrameWindow = {
    parent,
    addEventListener: (_type, next) => {
      box.listener = next;
    },
  };
  const mermaid: FrameMermaid = { initialize: (config) => configs.push(config), render };

  return {
    sent,
    configs,
    start: () => frameMain(mermaid, win),
    deliver: (data: unknown, source: unknown = parent) => box.listener?.({ data, source }),
  };
}

const REQUEST = {
  type: "render",
  id: 4,
  source: "graph TD\n A-->B",
  theme: { dark: true, vars: { primaryColor: "#112233" } },
};

const NONCE = "n0nce-12345";

const flush = (): Promise<void> => new Promise((resolve) => setTimeout(resolve, 0));

test("the frame announces itself once the engine is ready", () => {
  const frame = setup(() => Promise.resolve({ svg: "<svg></svg>" }));

  frame.start();

  assert.deepEqual(frame.sent[0], { type: "ready" });
});

test("a render request draws with strict security, plain labels and the app's colours", async () => {
  const frame = setup(() => Promise.resolve({ svg: "<svg></svg>" }));

  frame.start();
  frame.deliver(REQUEST);
  await flush();

  assert.deepEqual(frame.sent.at(-1), { type: "done", id: 4, svg: "<svg></svg>" });

  const config = JSON.stringify(frame.configs.at(-1));

  assert.ok(config.includes('"securityLevel":"strict"'));
  assert.ok(config.includes('"htmlLabels":false'));
  assert.ok(config.includes('"primaryColor":"#112233"'));
});

test("an engine error becomes a short failed reply for that request only", async () => {
  const frame = setup(() =>
    Promise.reject(new Error(`Parse error on line 2:\n${"x".repeat(500)}`)),
  );

  frame.start();
  frame.deliver(REQUEST);
  await flush();

  const reply = frame.sent.at(-1);

  assert.ok(typeof reply === "object" && reply !== null && "reason" in reply);
  assert.equal(reply.reason, "Parse error on line 2:");
});

test("output over 2 MiB is refused inside the frame too", async () => {
  const frame = setup(() => Promise.resolve({ svg: `<svg>${"x".repeat(2 * 1024 * 1024)}</svg>` }));

  frame.start();
  frame.deliver(REQUEST);
  await flush();

  assert.deepEqual(frame.sent.at(-1), {
    type: "failed",
    id: 4,
    reason: "the drawing is over 2 MiB",
  });
});

test("messages from anyone but the parent, and malformed ones, are ignored", async () => {
  const frame = setup(() => Promise.resolve({ svg: "<svg></svg>" }));

  frame.start();
  frame.deliver(REQUEST, { other: true });
  frame.deliver({ type: "render", id: "x" });
  frame.deliver("render");
  frame.deliver(null);
  await flush();

  assert.equal(frame.sent.length, 1);
});

test("the serialised frame works with nothing but the engine and window it is given", async () => {
  const mermaid: FrameMermaid = {
    initialize: () => undefined,
    render: () => Promise.resolve({ svg: "<svg></svg>" }),
  };
  const posts: unknown[] = [];
  const box: { listener: Listener | null } = { listener: null };
  const parent = { postMessage: (message: unknown) => posts.push(message) };
  const win = {
    parent,
    addEventListener: (_type: string, next: Listener) => {
      box.listener = next;
    },
  };
  const run = new Function("mermaid", "win", `(${frameMain.toString()})(mermaid, win)`);

  run(mermaid, win);
  box.listener?.({ data: REQUEST, source: parent });
  await flush();

  assert.deepEqual(posts, [{ type: "ready" }, { type: "done", id: 4, svg: "<svg></svg>" }]);
});

test("the frame document loads the engine by URL and its code cannot close the script tag", () => {
  const html = frameDocument("https://app.example/assets/mermaid.min-abc.js", NONCE);

  assert.ok(
    html.includes(
      '<script nonce="n0nce-12345" src="https://app.example/assets/mermaid.min-abc.js"></script>',
    ),
  );
  assert.equal(html.split("</script>").length, 3);
});

test("a hostile engine URL cannot break out of the frame document", () => {
  const html = frameDocument('https://x.example/a.js"></script><script>alert(1)</script>', NONCE);

  assert.equal(html.split("<script").length, 3);
  assert.equal(html.split("</script>").length, 3);
});

test("the frame reports a missing engine instead of failing silently", () => {
  const html = frameDocument("https://app.example/assets/mermaid.min-abc.js", NONCE);

  assert.ok(html.includes("window.mermaid ?"));
  assert.ok(html.includes('type: "gone"'));
});

test("the frame blocks all network before the engine or any diagram text runs", () => {
  const html = frameDocument("https://app.example/assets/mermaid.min-abc.js", NONCE);
  const policy = /<meta http-equiv="Content-Security-Policy" content="([^"]+)">/.exec(html)?.[1];

  assert.ok(policy !== undefined);
  assert.ok(html.indexOf("Content-Security-Policy") < html.indexOf("<script"));
  assert.ok(policy.includes("default-src 'none'"));
  assert.ok(policy.includes("script-src 'nonce-n0nce-12345'"));
  assert.ok(policy.includes("img-src data:"));
  assert.ok(!/connect-src|img-src[^;]*(https?:|\*)/.test(policy));
  assert.equal(html.split('nonce="n0nce-12345"').length, 3);
});

test("a nonce that could break the policy is refused", () => {
  assert.throws(() => frameDocument("https://app.example/a.js", "x'; img-src *"));
});

test("the frame refuses multibyte SVG past the UTF-8 output cap", async () => {
  const frame = setup(() => Promise.resolve({ svg: `<svg>${"😀".repeat(524_288)}</svg>` }));

  frame.start();
  frame.deliver(REQUEST);
  await flush();

  assert.deepEqual(frame.sent.at(-1), {
    type: "failed",
    id: 4,
    reason: "the drawing is over 2 MiB",
  });
});
