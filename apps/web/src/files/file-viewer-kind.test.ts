import assert from "node:assert/strict";
import { test } from "node:test";

import { resolveFileRef } from "../file-links/file-link-scan.ts";
import { folderIndex, hasSourceToggle, isBinaryKind, viewerKind } from "./file-viewer-kind.ts";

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

test("a link in a nested markdown file resolves to its root-relative path", () => {
  const files = ["README.md", "docs/a.md", "docs/guide.md", "docs/img/a.png", "assets/x.png"];
  const index = folderIndex("/repo", files, "docs");

  assert.equal(resolveFileRef("guide.md", index)?.path, "docs/guide.md");
  assert.equal(resolveFileRef("./img/a.png", index)?.path, "docs/img/a.png");
  assert.equal(resolveFileRef("../README.md:4", index)?.path, "README.md");
});

test("a parent-relative image resolves against the markdown file's folder", () => {
  const index = folderIndex("/repo", ["docs/a.md", "assets/x.png"], "docs");

  assert.equal(resolveFileRef("../assets/x.png", index)?.path, "assets/x.png");
});

test("a link cannot climb out of the root or reach an unlisted file", () => {
  const index = folderIndex("/repo", ["docs/a.md", "x.png"], "docs");

  assert.equal(resolveFileRef("../../x.png", index), null);
  assert.equal(resolveFileRef("../missing.png", index), null);
  assert.equal(resolveFileRef("docs/a.md", index), null);
});

test("an absolute path under the root still means the root-relative file", () => {
  const index = folderIndex("/repo", ["docs/a.md", "x.png"], "docs");

  assert.equal(resolveFileRef("/repo/x.png", index)?.path, "x.png");
});

test("a markdown file at the root sees every file by its listed name", () => {
  const index = folderIndex("/repo/", ["README.md", "docs/a.md"], "");

  assert.equal(resolveFileRef("docs/a.md", index)?.path, "docs/a.md");
  assert.equal(index.rootPrefix, "/repo/");
});

test("html and htm open as html with a source toggle", () => {
  assert.equal(viewerKind("a/index.html"), "html");
  assert.equal(viewerKind("a/old.HTM"), "html");
  assert.ok(hasSourceToggle("html"));
});

test("pdf and office names open as their own kinds and read as bytes", () => {
  assert.equal(viewerKind("a/Report.PDF"), "pdf");

  for (const path of ["a.docx", "b.XLSX", "c.pptx"]) {
    assert.equal(viewerKind(path), "office", path);
  }

  assert.equal(isBinaryKind("pdf") && isBinaryKind("office"), true);
});
