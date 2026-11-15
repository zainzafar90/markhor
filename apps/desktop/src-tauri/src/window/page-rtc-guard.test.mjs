import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import vm from "node:vm";

const script = readFileSync(new URL("page-rtc-guard.js", import.meta.url), "utf8");
const names = ["RTCPeerConnection", "webkitRTCPeerConnection", "RTCDataChannel"];

test("the guard removes WebRTC before page scripts and it stays gone", () => {
  const window = { fetch: () => "kept" };

  for (const name of names) {
    window[name] = function Original() {};
  }

  window.window = window;
  vm.runInNewContext(script, window);

  for (const name of names) {
    assert.equal(window[name], undefined, name);
    assert.throws(() => {
      window[name] = function Again() {};
    }, TypeError);
    assert.equal(window[name], undefined, name);
    assert.throws(() => Object.defineProperty(window, name, { value: 1 }), TypeError);
  }

  assert.equal(window.fetch(), "kept");
});
