import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const read = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), "utf8");

test("mobile deep links register the zenro custom scheme", () => {
  const config = JSON.parse(read("tauri.conf.json"));

  assert.ok(
    config.plugins["deep-link"].mobile?.some(
      (entry) => entry.scheme.includes("zenro") && entry.appLink === false,
    ),
  );
});

test("release ATS does not permit local cleartext networking", () => {
  assert.equal(read("Info.ios.plist").includes("NSAllowsLocalNetworking"), false);
});

test("Apple credential and Objective-C dependencies are target gated", () => {
  const manifest = read("Cargo.toml");
  const shared = manifest.split("[dependencies]")[1].split("[target.")[0];
  const apple = manifest.split("[target.'cfg(target_vendor = \"apple\")'.dependencies]")[1];

  for (const dependency of ["security-framework", "objc2", "block2"]) {
    assert.equal(shared.includes(`${dependency} =`), false);
    assert.ok(apple.split("[target.")[0].includes(`${dependency} =`));
  }
});
