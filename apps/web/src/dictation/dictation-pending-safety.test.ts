import assert from "node:assert/strict";
import { test } from "node:test";

import { rig } from "./dictation-take-fixture.ts";
import { createTakeController } from "./dictation-take-controller.ts";
import type { Recognizer, RecognizerEvent } from "./dictation-recognizer.ts";
import { AWAY_GRACE_MS, TICK_MS, type PressSource } from "./dictation-take.ts";

function noEvent(event: RecognizerEvent): never {
  throw new Error(`no take started for ${event.kind}`);
}

test("releasing a held key or button cancels a microphone still awaiting permission", () => {
  const sources: PressSource[] = ["key", "pointer"];

  for (const source of sources) {
    const { controller, clock, emit, calls, delivered } = rig();

    controller.press(source);
    clock.advance(500);
    controller.release(source);
    emit({ kind: "listening" });
    emit({ kind: "final", text: "late speech" });

    assert.equal(controller.get().view.phase, "idle", source);
    assert.ok(calls.includes("cancel"), source);
    assert.deepEqual(delivered, [], source);
  }
});

test("hiding the window cancels a pending microphone even if permission later completes", () => {
  const { controller, emit, calls, delivered } = rig();

  controller.toggle();
  controller.hide();
  emit({ kind: "listening" });
  emit({ kind: "final", text: "late speech" });

  assert.equal(controller.get().view.phase, "idle");
  assert.ok(calls.includes("cancel"));
  assert.deepEqual(delivered, []);
});

test("permission completion keeps the take when the prompt still owns focus", () => {
  let foreground = true;
  let emit: (event: RecognizerEvent) => void = noEvent;
  let cancelled = 0;
  const recognizer: Recognizer = {
    kind: "mock",
    levels: false,
    start(_options, send) {
      emit = send;
      return { stop() {}, cancel: () => ((cancelled += 1), Promise.resolve(true)) };
    },
  };
  const deps = {
    recognizer: () => recognizer,
    language: () => null,
    begin: () => "draft",
    finish: () => null,
    now: () => 0,
    later: () => () => {},
    every: () => () => {},
    foreground: () => foreground,
  };
  const controller = createTakeController(deps);

  controller.toggle();
  controller.stop();
  foreground = false;
  emit({ kind: "listening" });

  assert.equal(cancelled, 0);
  assert.equal(controller.get().view.phase, "listening");
  controller.stop();
  assert.equal(controller.get().view.phase, "finishing");
});

test("a take whose window lost focus before the microphone opened is cancelled unheard", () => {
  let foreground = false;
  const { controller, clock, emit, calls, delivered } = rig({ foreground: () => foreground });

  controller.toggle();
  controller.stop();
  emit({ kind: "listening" });
  emit({ kind: "partial", text: "words from another app" });
  clock.advance(AWAY_GRACE_MS + TICK_MS);

  assert.equal(controller.get().view.phase, "idle");
  assert.ok(calls.includes("cancel"));
  assert.deepEqual(delivered, []);
  foreground = true;
});

test("a take keeps listening when focus returns within the grace after a permission prompt", () => {
  let foreground = false;
  const { controller, clock, emit, calls } = rig({ foreground: () => foreground });

  controller.toggle();
  controller.stop();
  emit({ kind: "listening" });
  foreground = true;
  clock.advance(AWAY_GRACE_MS + TICK_MS);

  assert.equal(controller.get().view.phase, "listening");
  assert.equal(calls.includes("cancel"), false);
});

test("pointer cancellation ends only the matching hold", () => {
  const held = rig();

  held.controller.press("pointer");
  held.emit({ kind: "listening" });
  held.controller.cancelHold("pointer");
  assert.equal(held.controller.get().view.phase, "finishing");

  const toggle = rig();

  toggle.controller.toggle();
  toggle.emit({ kind: "listening" });
  toggle.controller.cancelHold("pointer");
  assert.equal(toggle.controller.get().view.phase, "listening");
  assert.equal(toggle.calls.includes("stop"), false);
});
