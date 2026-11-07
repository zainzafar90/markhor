import assert from "node:assert/strict";
import { test } from "node:test";

import { folderName, inferHome, machineState, shortParent } from "./environment-rows-model.ts";

test("a parent under home shortens to ~", () => {
  assert.equal(shortParent("/Users/z/projects/fun/markhor", "/Users/z"), "~/projects/fun");
  assert.equal(shortParent("/Users/z/markhor", "/Users/z"), "~");
});

test("a path outside home keeps its full parent", () => {
  assert.equal(shortParent("/srv/apps/site", "/Users/z"), "/srv/apps");
  assert.equal(shortParent("/Users/zed/site", "/Users/z"), "/Users/zed");
  assert.equal(shortParent("/Users/z/projects/fun", null), "/Users/z/projects");
});

test("a root path, a top folder and a Windows path", () => {
  assert.equal(shortParent("/", "/Users/z"), "");
  assert.equal(shortParent("/srv", "/Users/z"), "/");
  assert.equal(shortParent("C:\\code\\site", null), "");
  assert.equal(shortParent("\\\\host\\share", null), "");
});

test("home is read from the usual user folders only", () => {
  assert.equal(inferHome("/Users/z/projects/a"), "/Users/z");
  assert.equal(inferHome("/home/deploy/site"), "/home/deploy");
  assert.equal(inferHome("/root/site"), "/root");
  assert.equal(inferHome("/srv/site"), null);
  assert.equal(inferHome("/Users"), null);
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
