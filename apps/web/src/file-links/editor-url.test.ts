import assert from "node:assert/strict";
import { test } from "node:test";

import { editorUrl, type EditorId, type EditorSite } from "./editor-url.ts";
import type { FileRef } from "./file-link-scan.ts";

const ROOT = "/home/me/app";
const LOCAL: EditorSite = { kind: "local" };
const VPS: EditorSite = { kind: "remote", host: "vps" };

function ref(path: string, line: number | null, column: number | null = null): FileRef {
  return { path, line, column, endLine: null };
}

const url = (editor: EditorId, site: EditorSite, file: FileRef): string => {
  const built = editorUrl({ editor, site, root: ROOT, ref: file });

  return built.kind === "ok" ? built.url : `refused: ${built.reason}`;
};

test("local urls carry the line and column", () => {
  const file = ref("src/a.ts", 12, 5);

  assert.equal(url("vscode", LOCAL, file), "vscode://file/home/me/app/src/a.ts:12:5");
  assert.equal(url("cursor", LOCAL, file), "cursor://file/home/me/app/src/a.ts:12:5");
  assert.equal(url("zed", LOCAL, file), "zed://file/home/me/app/src/a.ts:12:5");
});

test("a line with no column ends at the line, and no line ends at the file", () => {
  assert.equal(url("vscode", LOCAL, ref("src/a.ts", 12)), "vscode://file/home/me/app/src/a.ts:12");
  assert.equal(url("vscode", LOCAL, ref("src/a.ts", null)), "vscode://file/home/me/app/src/a.ts");
  assert.equal(
    url("vscode", LOCAL, ref("src/a.ts", null, 5)),
    "vscode://file/home/me/app/src/a.ts",
  );
});

test("a range opens at its first line", () => {
  const range = { ...ref("src/a.ts", 12), endLine: 20 };

  assert.equal(url("vscode", LOCAL, range), "vscode://file/home/me/app/src/a.ts:12");
});

test("remote VS Code and Cursor urls keep the line, unlike T3 which always ends at 1:1", () => {
  const file = ref("src/a.ts", 12, 5);

  assert.equal(
    url("vscode", VPS, file),
    "vscode://vscode-remote/ssh-remote+vps/home/me/app/src/a.ts:12:5",
  );
  assert.equal(
    url("cursor", VPS, file),
    "cursor://vscode-remote/ssh-remote+vps/home/me/app/src/a.ts:12:5",
  );
});

test("remote Zed keeps the line and column", () => {
  assert.equal(url("zed", VPS, ref("src/a.ts", 12)), "zed://ssh/vps/home/me/app/src/a.ts:12");
  assert.equal(url("zed", VPS, ref("src/a.ts", 12, 5)), "zed://ssh/vps/home/me/app/src/a.ts:12:5");
  assert.equal(url("zed", VPS, ref("src/a.ts", null)), "zed://ssh/vps/home/me/app/src/a.ts");
});

test("a bare remote VS Code link ends at 1:1 so it opens a file, not a folder", () => {
  const bare = ref("src/a.ts", null);

  assert.equal(
    url("vscode", VPS, bare),
    "vscode://vscode-remote/ssh-remote+vps/home/me/app/src/a.ts:1:1",
  );
  assert.equal(
    url("cursor", VPS, bare),
    "cursor://vscode-remote/ssh-remote+vps/home/me/app/src/a.ts:1:1",
  );
});

test("each path segment is percent-encoded", () => {
  const file = ref("docs/release notes/a#b?c%d.md", 3);

  assert.equal(
    url("vscode", LOCAL, file),
    "vscode://file/home/me/app/docs/release%20notes/a%23b%3Fc%25d.md:3",
  );
});

test("paths that climb out or are malformed are refused", () => {
  for (const path of ["../x", "a/../../x", "/etc/hosts", "", "a/./b", "a//b", "a\0b", "a\\b"]) {
    assert.match(url("vscode", LOCAL, ref(path, 1)), /^refused/, path);
  }
});

test("a name with a colon is refused because the editor would read it as a position", () => {
  for (const path of ["jump:1", "src/a.ts:12", "docs/x:y/b.md", "a/b:3:4"]) {
    assert.match(url("vscode", LOCAL, ref(path, null)), /^refused: .*colon/, path);
    assert.match(url("zed", VPS, ref(path, 3)), /^refused: .*colon/, path);
  }
});

test("a name with an encoded colon is just a name", () => {
  assert.equal(url("vscode", LOCAL, ref("a%3A1", null)), "vscode://file/home/me/app/a%253A1");
});

test("a root that is not absolute is refused", () => {
  const built = editorUrl({ editor: "vscode", site: LOCAL, root: "app", ref: ref("a.ts", 1) });

  assert.equal(built.kind, "refused");
});

test("ssh hosts that could smuggle options or paths are refused", () => {
  for (const host of [
    "",
    "-oProxyCommand=x",
    "a b",
    "vps;ls",
    "vps/x",
    "vps?x",
    "vps:22",
    "v#ps",
  ]) {
    const site: EditorSite = { kind: "remote", host };

    assert.match(url("vscode", site, ref("a.ts", 1)), /^refused/, host);
  }

  const user: EditorSite = { kind: "remote", host: "me@vps.example.com" };

  assert.match(url("vscode", user, ref("a.ts", 1)), /^vscode:/);
});
