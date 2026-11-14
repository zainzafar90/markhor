import assert from "node:assert/strict";
import { test } from "node:test";

import { fileIndex } from "../../file-links/file-link-scan.ts";
import { directImagePlan, localImagePlan, remoteHost } from "./rich-image-rules.ts";

const INDEX = fileIndex("/work/app", ["public/hero.png", "docs/a b.png", "README.md"]);

test("an https image shows its host on the chip, and no other scheme gets a chip", () => {
  assert.equal(remoteHost("https://cdn.example.com/a/b.png?x=1"), "cdn.example.com");
  assert.equal(remoteHost("http://cdn.example.com/a.png"), null);
  assert.equal(remoteHost("data:image/png;base64,AAAA"), null);
  assert.equal(remoteHost("javascript:alert(1)"), null);
  assert.equal(remoteHost("not a url"), null);
});

test("credentials and ports in an image URL never reach the chip, so a link cannot dress up its host", () => {
  assert.equal(remoteHost("https://user:pw@evil.example:8443/x.png"), "evil.example");
});

test("a lookalike host keeps its full name, so the reader sees what will load", () => {
  assert.equal(remoteHost("https://cdn.example.com.evil.test/x.png"), "cdn.example.com.evil.test");
});

test("outside a chat, a path stays a label and nothing is read", () => {
  assert.deepEqual(
    localImagePlan({ links: false, index: null, canRead: true }, "public/hero.png"),
    {
      kind: "label",
    },
  );
});

test("without an image read on this server, a listed path stays a label rather than claiming it is missing", () => {
  assert.deepEqual(
    localImagePlan({ links: true, index: INDEX, canRead: false }, "public/hero.png"),
    {
      kind: "label",
    },
  );
});

test("until the file list loads, the plan waits", () => {
  assert.deepEqual(localImagePlan({ links: true, index: null, canRead: true }, "public/hero.png"), {
    kind: "waiting",
  });
});

test("a listed path is read by its listed name, relative or under the chat folder", () => {
  const listed = { links: true, index: INDEX, canRead: true };

  assert.deepEqual(localImagePlan(listed, "public/hero.png"), {
    kind: "read",
    path: "public/hero.png",
  });
  assert.deepEqual(localImagePlan(listed, "./public/hero.png"), {
    kind: "read",
    path: "public/hero.png",
  });
  assert.deepEqual(localImagePlan(listed, "/work/app/docs/a b.png"), {
    kind: "read",
    path: "docs/a b.png",
  });
});

test("an unlisted, outside or dot-dot path is not found and never read", () => {
  const listed = { links: true, index: INDEX, canRead: true };

  for (const path of [
    "secret.png",
    "../public/hero.png",
    "/etc/passwd",
    "public/../README.md",
    "public/hero.png/",
  ]) {
    assert.deepEqual(localImagePlan(listed, path), { kind: "not_found", path }, path);
  }
});

test("a direct read needs no file list, so an ignored file still loads", () => {
  assert.deepEqual(directImagePlan({ links: true, canRead: true }, "build/out.png"), {
    kind: "read",
    path: "build/out.png",
  });
  assert.deepEqual(directImagePlan({ links: false, canRead: true }, "build/out.png"), {
    kind: "label",
  });
  assert.deepEqual(directImagePlan({ links: true, canRead: false }, "build/out.png"), {
    kind: "label",
  });
});
