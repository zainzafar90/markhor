import assert from "node:assert/strict";
import { test } from "node:test";

import { folderName, machineState, parentPath } from "./environment-rows-model.ts";

test("the parent is the full folder above, never a guessed ~", () => {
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

test("only a connection that is not up shows a state", () => {
  assert.equal(machineState("online"), null);
  assert.equal(machineState("connecting"), "Reconnecting");
  assert.equal(machineState("offline"), "Offline");
  assert.equal(machineState("unauthorized"), "Offline");
});
