import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const read = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), "utf8");

test("mobile deep links register the markhor custom scheme", () => {
  const config = JSON.parse(read("tauri.conf.json"));

  assert.ok(
    config.plugins["deep-link"].mobile?.some(
      (entry) => entry.scheme.includes("markhor") && entry.appLink === false,
    ),
  );
});

test("the Android shell shares the iOS bundle id and bundled page", () => {
  const android = JSON.parse(read("tauri.android.conf.json"));
  const ios = JSON.parse(read("tauri.ios.conf.json"));

  assert.equal(android.identifier, ios.identifier);
  assert.equal(android.build.frontendDist, ios.build.frontendDist);
  assert.ok(android.bundle.android.minSdkVersion >= 24);
});

test("the Android plugin exposes no page-callable command and refuses backups", () => {
  const build = read("plugins/markhor-android/build.rs");
  const manifest = read("plugins/markhor-android/android/src/main/AndroidManifest.xml");

  assert.ok(build.includes("COMMANDS: &[&str] = &[]"));
  assert.ok(manifest.includes('android:allowBackup="false"'));
  assert.ok(manifest.includes("android:dataExtractionRules"));
  assert.ok(manifest.includes("android:fullBackupContent"));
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

test("Android release refuses cleartext and debug allows only loopback", () => {
  const dir = "plugins/markhor-android/android/src";
  const release = read(`${dir}/release/res/xml/markhor_network_security.xml`);
  const debug = read(`${dir}/debug/res/xml/markhor_network_security.xml`);

  assert.equal(release.includes('cleartextTrafficPermitted="true"'), false);
  assert.deepEqual([...debug.matchAll(/<domain [^>]*>([^<]+)</g)].map((m) => m[1]).sort(), [
    "127.0.0.1",
    "localhost",
  ]);
});
