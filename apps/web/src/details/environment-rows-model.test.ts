import assert from "node:assert/strict";
import { test } from "node:test";

import { folderName, machineState, parentPath, showsBranchRow } from "./environment-rows-model.ts";

test("without a home the parent is the full folder above", () => {
  assert.equal(parentPath("/Users/z/projects/fun/markhor"), "/Users/z/projects/fun");
  assert.equal(parentPath("/Users/Shared/sites/app"), "/Users/Shared/sites");
  assert.equal(parentPath("/srv"), "/");
  assert.equal(parentPath("/"), "/");
});

test("Windows drive and share paths keep their location", () => {
  assert.equal(parentPath("C:\\code\\site"), "C:\\code");
  assert.equal(parentPath("\\\\host\\share\\app"), "\\\\host\\share");
  assert.equal(folderName("C:\\code\\site\\"), "site");
});

test("the folder name is the last part", () => {
  assert.equal(folderName("/Users/z/markhor/"), "markhor");
  assert.equal(folderName("/"), "/");
});

test("a parent under the server's home is shortened with ~", () => {
  assert.equal(parentPath("/Users/z/projects/markhor", "/Users/z"), "~/projects");
  assert.equal(parentPath("/Users/z/markhor", "/Users/z/"), "~");
  assert.equal(parentPath("C:\\Users\\z\\code\\site", "C:\\Users\\z"), "~\\code");
});

test("a parent outside home, or with no home, stays absolute", () => {
  assert.equal(parentPath("/Users/zed/work/app", "/Users/z"), "/Users/zed/work");
  assert.equal(parentPath("/srv/sites/app", "/Users/z"), "/srv/sites");
  assert.equal(parentPath("/Users/z/projects/markhor", undefined), "/Users/z/projects");
  assert.equal(parentPath("/Users/z/projects/markhor", ""), "/Users/z/projects");
});

test("a folder that is home itself has its parent above home", () => {
  assert.equal(parentPath("/Users/z", "/Users/z"), "/Users");
});

test("only a connection that is not up shows a state", () => {
  assert.equal(machineState("online"), null);
  assert.equal(machineState("connecting"), "Reconnecting");
  assert.equal(machineState("offline"), "Offline");
  assert.equal(machineState("unauthorized"), "Offline");
});

test("the branch row holds its place while git is still being read", () => {
  const idle = { branch: null, inProject: false, detached: false, loading: false };

  assert.equal(showsBranchRow(idle), false);
  assert.equal(showsBranchRow({ ...idle, loading: true }), true);
  assert.equal(showsBranchRow({ ...idle, inProject: true }), true);
  assert.equal(showsBranchRow({ ...idle, detached: true }), true);
  assert.equal(showsBranchRow({ ...idle, branch: "main" }), true);
});
