import assert from "node:assert/strict";
import { afterEach, test } from "node:test";

import type { ApiResult } from "../api/api-result.ts";
import type { FileText } from "../contract/workspace/folder-files-contract.ts";
import type { ErrorCode } from "../contract/conversation/reply-contract.ts";
import { openEditorUrl, openFileInEditor, type EditorOpenInput } from "./editor-open.ts";
import type { FileRef } from "./file-link-scan.ts";

const REF: FileRef = { path: "src/a.ts", line: 12, endLine: null, column: 5 };
const FILE: FileText = {
  environment_id: "e",
  root_id: null,
  path: "a",
  size: 1,
  text: "x",
  truncated: false,
  exact: null,
  edit: { kind: "read_only", reason: "edits_disabled" },
};

function memory(entries: Record<string, string> = {}): EditorOpenInput["storage"] {
  const data = new Map(Object.entries(entries));

  return {
    getItem: (key) => data.get(key) ?? null,
    setItem: (key, value) => void data.set(key, value),
    removeItem: (key) => void data.delete(key),
  };
}

function rejected(code: ErrorCode): ApiResult<FileText> {
  return {
    kind: "rejected",
    status: 403,
    retryAfterMs: null,
    error: { environment_id: null, error: code, message: "no" },
  };
}

function setup(over: Partial<EditorOpenInput> = {}) {
  Reflect.set(globalThis, "window", {});
  const opened: string[] = [];
  const copied: string[] = [];
  const reads: string[] = [];
  const input: EditorOpenInput = {
    envKey: "http://127.0.0.1:7420",
    root: "/Users/me/app",
    ref: REF,
    storage: memory(),
    read: async (path) => {
      reads.push(path);

      return { kind: "ok", status: 200, value: FILE };
    },
    navigate: (url) => void opened.push(url),
    copy: async (text) => {
      copied.push(text);

      return { kind: "copied" };
    },
    ...over,
  };

  return { input, opened, copied, reads };
}

test("a local chat opens VS Code at the line after the file check", async () => {
  const { input, opened, reads } = setup();

  assert.equal(await openFileInEditor(input), null);
  assert.deepEqual(reads, ["src/a.ts"]);
  assert.deepEqual(opened, ["vscode://file/Users/me/app/src/a.ts:12:5"]);
});

test("a picked editor beats the saved one", async () => {
  const { input, opened } = setup({ editor: "zed", storage: memory({ "markhor.editor": "none" }) });

  assert.equal(await openFileInEditor(input), null);
  assert.equal(opened.length, 1);
  assert.match(opened[0] ?? "", /^zed:/);
});

test("a chat on another server opens over ssh with the line kept", async () => {
  const { input, opened } = setup({
    envKey: "http://vps.example.com:7420",
    root: "/home/me/app",
    storage: memory({ "markhor.editor": "cursor" }),
  });

  assert.equal(await openFileInEditor(input), null);
  assert.deepEqual(opened, [
    "cursor://vscode-remote/ssh-remote+vps.example.com/home/me/app/src/a.ts:12:5",
  ]);
});

test("with no editor chosen, the click copies the full path and position", async () => {
  const { input, opened, copied } = setup({ storage: memory({ "markhor.editor": "none" }) });
  const message = await openFileInEditor(input);

  assert.deepEqual(opened, []);
  assert.deepEqual(copied, ["/Users/me/app/src/a.ts:12:5"]);
  assert.match(message ?? "", /Copied/);
});

test("a remote server with no ssh host copies the path and says what to set", async () => {
  const { input, opened, copied } = setup({ envKey: "http://127.0.0.1:7420/v1/peers/mac" });
  const message = await openFileInEditor(input);

  assert.deepEqual(opened, []);
  assert.equal(copied.length, 1);
  assert.match(message ?? "", /SSH host/);
});

test("a file that resolves outside the folder never opens", async () => {
  const { input, opened } = setup({ read: async () => rejected("path_outside_home") });
  const message = await openFileInEditor(input);

  assert.deepEqual(opened, []);
  assert.match(message ?? "", /outside/);
});

test("an unusable ssh host is refused, not passed to the editor", async () => {
  const { input, opened } = setup({
    envKey: "http://vps.example.com:7420",
    storage: memory({ "markhor.editor.ssh-host:http://vps.example.com:7420": "-oProxyCommand=x" }),
  });
  const message = await openFileInEditor(input);

  assert.deepEqual(opened, []);
  assert.match(message ?? "", /SSH host/);
});

test("a real file named jump:1 never reaches an editor that would open jump", async () => {
  const jump: FileRef = { path: "jump:1", line: null, endLine: null, column: null };
  const { input, opened, reads } = setup({ ref: jump });
  const message = await openFileInEditor(input);

  assert.deepEqual(reads, ["jump:1"]);
  assert.deepEqual(opened, []);
  assert.match(message ?? "", /colon/);
});

test("before the file list loads there is no folder to build a url from", async () => {
  const { input, opened } = setup({ root: null });

  assert.match((await openFileInEditor(input)) ?? "", /loading/i);
  assert.deepEqual(opened, []);
});

afterEach(() => Reflect.deleteProperty(globalThis, "window"));

test("the desktop app gets the url and root, never a navigation", () => {
  const calls: string[][] = [];
  const navigated: string[] = [];

  Reflect.set(globalThis, "window", {
    __markhorShell: {
      editor: {
        open: (url: string, root: string) => {
          calls.push([url, root]);

          return Promise.resolve();
        },
      },
    },
  });
  openEditorUrl("vscode://file/a/b.ts", "/a", (url) => navigated.push(url));

  assert.deepEqual(calls, [["vscode://file/a/b.ts", "/a"]]);
  assert.deepEqual(navigated, []);
});

test("a browser navigates to the editor url", () => {
  const navigated: string[] = [];

  Reflect.set(globalThis, "window", {});
  openEditorUrl("vscode://file/a/b.ts", "/a", (url) => navigated.push(url));

  assert.deepEqual(navigated, ["vscode://file/a/b.ts"]);
});

test("openFileInEditor sends the desktop app the url, so every caller works", async () => {
  const calls: string[][] = [];
  const { input, opened } = setup();

  Reflect.set(globalThis, "window", {
    __markhorShell: {
      editor: {
        open: (url: string, root: string) => {
          calls.push([url, root]);

          return Promise.resolve();
        },
      },
    },
  });

  assert.equal(await openFileInEditor(input), null);
  assert.equal(calls.length, 1);
  assert.equal(calls[0]?.[1], "/Users/me/app");
  assert.deepEqual(opened, []);
});
