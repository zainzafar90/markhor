import assert from "node:assert/strict";
import { test } from "node:test";

import {
  heatFor,
  isDust,
  jetColour,
  parseRgb,
  stepParticles,
  surgeAt,
  type HeatInput,
} from "./model-picker-effort-heat.ts";

const input: HeatInput = {
  intensity: 1,
  knobX: 200,
  height: 38,
  nowMs: 2000,
  boostStartMs: 0,
  colour: [92, 224, 192],
  random: () => 0.5,
};

const CLAUDE = ["default", "low", "medium", "high", "xhigh", "max"];

test("heat rises with effort and low levels stay cold", () => {
  const heats = CLAUDE.map((effort) => heatFor(effort, CLAUDE));

  assert.deepEqual(heats.slice(0, 4), [0, 0, 0.08, 0.33]);
  assert.ok(heats[3]! < heats[4]! && heats[4]! < heats[5]!);
  assert.equal(heats[5], 1);
  assert.equal(heatFor("future", CLAUDE), 0);
});

test("the agent's top stop burns at full, whatever it is called", () => {
  const codex = ["default", "low", "medium", "high", "xhigh", "max", "ultra"];
  const claude = [...CLAUDE, "ultracode", "ultrathink"];

  assert.equal(heatFor("ultra", codex), 1);
  assert.ok(heatFor("max", codex) < 1);
  assert.equal(heatFor("ultrathink", claude), 1);
  assert.equal(heatFor("xhigh", ["low", "medium", "high", "xhigh"]), 1);
});

test("a model that stops at high never burns", () => {
  assert.equal(heatFor("high", ["low", "medium", "high"]), 0.33);
});

test("medium is only dust", () => {
  assert.equal(isDust(heatFor("medium", CLAUDE)), true);
  assert.equal(isDust(heatFor("high", CLAUDE)), false);
  assert.equal(isDust(0), false);
});

test("max throws flames and streaks behind the knob", () => {
  const particles = stepParticles([], input);

  assert.equal(particles.filter((particle) => particle.kind === "flame").length, 10);
  assert.equal(particles.filter((particle) => particle.kind === "streak").length, 1);
  assert.equal(
    particles.every((particle) => particle.vx < 0),
    true,
  );
});

test("the cold spawn nothing and old flames burn out", () => {
  let particles = stepParticles([], input);

  for (let frame = 0; frame < 60; frame++) {
    particles = stepParticles(particles, { ...input, intensity: 0 });
  }

  assert.deepEqual(particles, []);
});

test("the surge kicks on arrival, then settles", () => {
  assert.equal(surgeAt(1000, 1000), 1.7);
  assert.equal(surgeAt(1600, 1000), 1);
  assert.equal(surgeAt(900, 1000), 1);
});

test("low flames run pale and max keeps the colour", () => {
  assert.deepEqual(jetColour([100, 200, 0], 1), [100, 200, 0]);
  assert.deepEqual(jetColour([100, 200, 0], 0), [255, 255, 255]);
});

test("colours are read from computed styles", () => {
  assert.deepEqual(parseRgb("rgb(92, 224, 192)"), [92, 224, 192]);
  assert.deepEqual(parseRgb("color(srgb 0 0.2 1)"), [0, 51, 255]);
  assert.equal(parseRgb("none"), null);
});
