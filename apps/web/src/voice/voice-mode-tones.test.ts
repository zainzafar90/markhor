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

function noop(): void {}

function slowResume(env: ReturnType<typeof fakeContext>): () => void {
  let release: () => void = noop;

  env.context.resume = () => new Promise<void>((resolve) => void (release = resolve));

  return () => release();
}

const wait = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

test("done fires after the tone, zero delay when off", async () => {
  const env = fakeContext();
  const calls: string[] = [];
  const on = openTones(
    () => true,
    () => env.context,
  );
  const off = openTones(
    () => false,
    () => env.context,
  );

  off.play("sent", () => calls.push("off"));
  assert.deepEqual(calls, ["off"]);
  on.play("listening", () => calls.push("on"));
  await wait(60);
  assert.deepEqual(calls, ["off"]);
  await wait(120);
  assert.deepEqual(calls, ["off", "on"]);
});

test("done waits for the audio context to resume", async () => {
  const env = fakeContext();
  const release = slowResume(env);
  const tones = openTones(
    () => true,
    () => env.context,
  );
  let done = 0;

  tones.play("listening", () => (done += 1));
  await wait(200);
  assert.equal(done, 0);
  release();
  await wait(60);
  assert.equal(done, 0);
  await wait(120);
  assert.equal(done, 1);
});

test("cancelling the wait or closing never fires done", async () => {
  const env = fakeContext();
  const release = slowResume(env);
  const tones = openTones(
    () => true,
    () => env.context,
  );
  let done = 0;

  tones.play("listening", () => (done += 1))();
  release();
  await wait(200);
  assert.equal(done, 0);
});
