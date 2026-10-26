import assert from "node:assert/strict";
import { test } from "node:test";

import { joinInFolder, folderIndex, viewerKind } from "./file-viewer-kind.ts";

test("image names open as images, whatever their case", () => {
  for (const path of ["a.png", "b/C.JPG", "d.jpeg", "e.gif", "f.webp", "g.avif", "h.svg"]) {
    assert.equal(viewerKind(path), "image", path);
  }
});

test("markdown names open rendered", () => {
  assert.equal(viewerKind("README.md"), "markdown");
  assert.equal(viewerKind("docs/guide.markdown"), "markdown");
});

test("everything else, and dotfiles that look like extensions, open as text", () => {
  assert.equal(viewerKind("src/main.rs"), "text");
  assert.equal(viewerKind(".png"), "text");
  assert.equal(viewerKind("Makefile"), "text");
});

test("a relative image path resolves against the markdown file's folder", () => {
  assert.equal(joinInFolder("docs", "img/a.png"), "docs/img/a.png");
  assert.equal(joinInFolder("", "img/a.png"), "img/a.png");
});

test("the folder's index lists its files by the names the markdown uses", () => {
  const files = ["README.md", "docs/a.md", "docs/img/a.png", "other/b.png"];
  const scoped = folderIndex("/repo", files, "docs");

  assert.equal(scoped.paths.has("img/a.png"), true);
  assert.equal(scoped.paths.has("other/b.png"), false);
  assert.equal(scoped.paths.has("docs/img/a.png"), false);
});

test("a markdown file at the root sees every file by its listed name", () => {
  const index = folderIndex("/repo/", ["README.md", "docs/a.md"], "");

  assert.equal(index.paths.has("docs/a.md"), true);
  assert.equal(index.rootPrefix, "/repo/");
});
