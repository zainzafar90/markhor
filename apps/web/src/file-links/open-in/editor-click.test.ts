import assert from "node:assert/strict";
import { afterEach, test } from "node:test";

import { openFileInEditor, type EditorOpenInput } from "../editor-open.ts";

afterEach(() => Reflect.deleteProperty(globalThis, "window"));

function click(saved: string): Promise<string | null> & { opened: string[] } {
  const opened: string[] = [];
  const data = new Map([["markhor.editor", saved]]);
  const input: EditorOpenInput = {
    envKey: "http://127.0.0.1:7420",
    root: "/app",
    ref: { path: "a.ts", line: 1, endLine: null, column: null },
    storage: {
      getItem: (key) => data.get(key) ?? null,
      setItem: () => undefined,
      removeItem: () => undefined,
    },
    read: async () => ({
      kind: "ok",
      status: 200,
      value: {
        environment_id: "e",
        root_id: null,
        path: "a",
        size: 1,
        text: "x",
        truncated: false,
        exact: null,
        edit: { kind: "read_only", reason: "edits_disabled" },
      },
    }),
    navigate: (url) => void opened.push(url),
    copy: async () => ({ kind: "copied" }),
  };

  return Object.assign(openFileInEditor(input), { opened });
}

function shell(installed: () => Promise<unknown>) {
  Reflect.set(globalThis, "window", { __markhorShell: { editor: { installed } } });
}

test("a browser keeps the saved editor", async () => {
  Reflect.set(globalThis, "window", {});
  const run = click("zed");
  await run;

  assert.match(run.opened[0] ?? "", /^zed:/);
});

test("a failed probe keeps the saved editor", async () => {
  shell(() => Promise.reject(new Error("probe down")));
  const run = click("zed");
  await run;

  assert.match(run.opened[0] ?? "", /^zed:/);
});

test("an installed saved editor is used", async () => {
  shell(async () => ["cursor", "zed"]);
  const run = click("zed");
  await run;

  assert.match(run.opened[0] ?? "", /^zed:/);
});
