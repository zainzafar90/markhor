import assert from "node:assert/strict";
import { test } from "node:test";

import { CAPPED, NO_SPEECH } from "./dictation-notice.ts";
import { rig } from "./dictation-take-fixture.ts";

test("a take stops itself at two minutes and keeps the words", () => {
  const { controller, emit, clock, calls, delivered } = rig();

  controller.toggle();
  emit({ kind: "listening" });

  for (let second = 0; second < 119; second += 1) {
    emit({ kind: "partial", text: `word ${second}` });
    clock.advance(1000);
  }

  assert.ok(!calls.includes("stop"));

  clock.advance(1000);

  assert.ok(calls.includes("stop"));

  emit({ kind: "final", text: "all of it" });

  assert.deepEqual(delivered, [{ text: "all of it", context: "draft-1" }]);
  assert.deepEqual(controller.get().notice, CAPPED);
});

test("the last 15 seconds show a countdown", () => {
  const { controller, emit, clock } = rig();

  const talk = (seconds: number): void => {
    for (let second = 0; second < seconds; second += 1) {
      emit({ kind: "partial", text: `talking ${clock.now()}` });
      clock.advance(1000);
    }
  };

  controller.toggle();
  emit({ kind: "listening" });
  talk(100);

  const view = controller.get().view;

  assert.equal(view.phase === "listening" && view.left, null);

  talk(10);

  const later = controller.get().view;

  assert.equal(later.phase === "listening" && later.left, 10);
});

test("ten seconds of silence before any word cancels with No speech heard", () => {
  const { controller, emit, clock, calls, delivered } = rig();

  controller.toggle();
  emit({ kind: "listening" });
  clock.advance(10_000);

  assert.ok(calls.includes("cancel"));
  assert.deepEqual(delivered, []);
  assert.deepEqual(controller.get().notice, NO_SPEECH);
  assert.equal(controller.get().view.phase, "idle");
});

test("ten seconds of silence after speech ends the take and keeps the words", () => {
  const { controller, emit, clock, calls, delivered } = rig();

  controller.toggle();
  emit({ kind: "listening" });
  emit({ kind: "partial", text: "then I stopped" });
  clock.advance(10_000);

  assert.ok(calls.includes("stop"));

  emit({ kind: "final", text: "then I stopped" });

  assert.equal(delivered.length, 1);
});

test("partials at 50 a second cause at most 8 renders a second", () => {
  const { controller, emit, clock, changes } = rig();

  controller.toggle();
  emit({ kind: "listening" });

  const before = changes();

  for (let step = 0; step < 50; step += 1) {
    emit({ kind: "partial", text: `word ${step}` });
    clock.advance(20);
  }

  assert.ok(changes() - before <= 8, `renders in one second: ${changes() - before}`);
  const view = controller.get().view;

  assert.equal(view.phase === "listening" && view.shown.partial, "word 49");
});

test("idle costs nothing: no timer is alive before a take or after one", () => {
  const { controller, emit, clock } = rig();

  assert.equal(clock.active(), 0);

  controller.toggle();
  emit({ kind: "listening" });

  assert.ok(clock.active() > 0);

  controller.cancel();

  assert.equal(clock.active(), 0);

  controller.toggle();
  emit({ kind: "listening" });
  controller.stop();
  emit({ kind: "final", text: "done" });

  assert.equal(clock.active(), 0);
});

test("level events alone cause no render", () => {
  const { controller, emit, changes } = rig();

  controller.toggle();
  emit({ kind: "listening" });

  const before = changes();

  for (let step = 0; step < 100; step += 1) {
    emit({ kind: "level", level: step / 100 });
  }

  assert.equal(changes(), before);
});
