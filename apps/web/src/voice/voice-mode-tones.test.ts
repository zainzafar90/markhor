import assert from "node:assert/strict";
import { test } from "node:test";

import { openTones, type ToneContext } from "./voice-mode-tones.ts";

type Beep = { hz: number; startAt: number; stopAt: number; peak: number };

function fakeContext() {
  const beeps: Beep[] = [];
  const state = { closed: 0, resumed: 0 };
  const context: ToneContext = {
    currentTime: 10,
    destination: {},
    resume: () => {
      state.resumed += 1;

      return Promise.resolve();
    },
    close: () => {
      state.closed += 1;

      return Promise.resolve();
    },
    createGain() {
      return {
        gain: { setValueAtTime() {}, exponentialRampToValueAtTime() {} },
        connect() {},
      };
    },
    createOscillator() {
      const beep: Beep = { hz: 0, startAt: 0, stopAt: 0, peak: 0 };

      beeps.push(beep);

      return {
        type: "sine",
        frequency: {
          set value(hz: number) {
            beep.hz = hz;
          },
          get value() {
            return beep.hz;
          },
        },
        connect() {},
        start: (at: number) => void (beep.startAt = at),
        stop: (at: number) => void (beep.stopAt = at),
      };
    },
  };

  return { context, beeps, state };
}

test("a tone plays short soft beeps on the audio context", () => {
  const env = fakeContext();
  const tones = openTones(
    () => true,
    () => env.context,
  );

  tones.play("sent");

  assert.ok(env.beeps.length >= 1);
  assert.ok(env.beeps.every((beep) => beep.stopAt - beep.startAt < 0.4));
  assert.ok(env.beeps.every((beep) => beep.hz > 200));
});

test("each kind of tone sounds different", () => {
  const first = fakeContext();
  const second = fakeContext();

  openTones(
    () => true,
    () => first.context,
  ).play("listening");
  openTones(
    () => true,
    () => second.context,
  ).play("reply");

  assert.notDeepEqual(
    first.beeps.map((beep) => beep.hz),
    second.beeps.map((beep) => beep.hz),
  );
});

test("a muted setting plays nothing, checked at each play", () => {
  const env = fakeContext();
  let on = false;
  const tones = openTones(
    () => on,
    () => env.context,
  );

  tones.play("sent");

  assert.equal(env.beeps.length, 0);

  on = true;
  tones.play("sent");

  assert.ok(env.beeps.length > 0);
});

test("closing releases the audio context once", () => {
  const env = fakeContext();
  const tones = openTones(
    () => true,
    () => env.context,
  );

  tones.close();
  tones.close();

  assert.equal(env.state.closed, 1);
});

test("a device with no audio context plays nothing and does not throw", () => {
  const tones = openTones(
    () => true,
    () => null,
  );

  tones.play("sent");
  tones.close();
});

test("playing after close does nothing", () => {
  const env = fakeContext();
  const tones = openTones(
    () => true,
    () => env.context,
  );

  tones.close();
  tones.play("sent");

  assert.equal(env.beeps.length, 0);
});

test("play reports how long the tone sounds, zero when off", () => {
  const env = fakeContext();
  const on = openTones(
    () => true,
    () => env.context,
  );
  const off = openTones(
    () => false,
    () => env.context,
  );

  assert.equal(Math.round(on.play("listening")), 120);
  assert.equal(Math.round(on.play("sent")), 210);
  assert.equal(off.play("sent"), 0);
});
