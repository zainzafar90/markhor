import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import vm from "node:vm";

const script = readFileSync(new URL("page-rtc-guard.js", import.meta.url), "utf8");
const names = ["RTCPeerConnection", "webkitRTCPeerConnection", "RTCDataChannel"];

function frame(origin) {
  const window = { fetch: () => "kept", origin };

  for (const name of names) {
    window[name] = function Original() {};
  }

  window.window = window;
  window.self = window;
  vm.runInNewContext(script, window);

  return window;
}

test("the shell and same-origin previews keep WebRTC", () => {
  for (const origin of ["http://127.0.0.1:7420", "http://localhost:5173"]) {
    const window = frame(origin);

    for (const name of names) {
      assert.equal(typeof window[name], "function", `${origin} ${name}`);
    }
  }
});

test("the guard removes WebRTC from opaque page frames and it stays gone", () => {
  const window = frame("null");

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
