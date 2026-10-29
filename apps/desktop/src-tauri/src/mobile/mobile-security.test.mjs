import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const read = (name) => readFileSync(new URL(name, import.meta.url), "utf8");

test("external opens sanitize and refuse credential URLs before invoking the opener", () => {
  const source = read("mobile-window.rs");
  const open = source.slice(
    source.indexOf("pub fn open_outside"),
    source.indexOf("pub fn server_url"),
  );

  assert.match(open, /external_url\(url\.clone\(\)\)/);
  assert.ok(open.indexOf("external_url(") < open.indexOf(".open_url("));
  assert.match(read("mobile-external.rs"), /set_fragment\(None\)/);
  assert.doesNotMatch(open, /log::\w+!\([^;]*\{error\}/s);
});

test("startup clears all historical website data before loading any origin", () => {
  const source = read("mobile-app.rs");

  assert.match(source, /clear_legacy_data\(app, finish_setup\)/);
  const cleanup = read("mobile-website-data.rs");

  assert.match(cleanup, /defaultDataStore/);
  assert.match(cleanup, /allWebsiteDataTypes/);
  assert.match(cleanup, /distantPast/);
  assert.match(cleanup, /removeDataOfTypes:[\s\S]*modifiedSince:[\s\S]*completionHandler:/);
  assert.match(cleanup, /RcBlock::new\(move \|\|/);
  assert.match(cleanup, /ready\(&app\)/);
});

test("credential fragments are refused before allowing local or paired navigations", () => {
  const source = read("mobile-window.rs");
  const decide = source.slice(source.indexOf("fn decide("), source.indexOf("pub fn navigate("));

  assert.match(decide, /if has_credential_fragment\(url\) \{\s*return false;/);
  assert.ok(decide.indexOf("has_credential_fragment(url)") < decide.indexOf("is_local(url)"));
});

test("legacy cleanup runs once so future launches preserve queued sends", () => {
  const cleanup = read("mobile-website-data.rs");

  assert.match(
    cleanup,
    /match keychain::website_data_cleaned\(\) \{\s*Ok\(true\) => return ready\(app\),/,
  );
  assert.match(cleanup, /keychain::mark_website_data_cleaned\(\)/);
  assert.ok(cleanup.indexOf("website_data_cleaned()") < cleanup.indexOf("defaultDataStore"));
});

test("invalid deep links log a fixed redacted reason", () => {
  const source = read("mobile-app.rs");

  assert.match(source, /log::warn!\("ignored a link: invalid pairing link"\)/);
  assert.doesNotMatch(read("../server/server-origin.rs"), /shown\(text\)/);
});

test("pairing navigation and window creation are inside the recoverable transition", () => {
  const source = read("mobile-commands.rs");
  const pairing = source.slice(
    source.indexOf("pub async fn start_pairing"),
    source.indexOf("#[tauri::command]"),
  );

  assert.match(pairing, /state\.switch\(/);
  assert.match(pairing, /keychain::restore_pairing/);
  assert.ok(pairing.indexOf("state.switch(") < pairing.indexOf("navigate(app, url)"));
  assert.match(pairing, /None => open_main/);
});

test("the documented web gate includes desktop security regressions", () => {
  const pkg = JSON.parse(read("../../../../web/package.json"));
  const root = read("../../../../../README.md");

  assert.match(pkg.scripts.test, /\.test\.mjs/);
  assert.match(root, /desktop.*security.*tests/i);
});
