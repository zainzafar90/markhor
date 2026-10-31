import assert from "node:assert/strict";
import { test } from "node:test";

import { dockArt } from "./dock/dock-art.ts";
import type { DockEntry, LampState } from "./dock/dock-lamp.ts";
import type { HeroArt } from "./hero-figure.tsx";
import type { HeroNode } from "./hero-node.ts";
import { depthOf, fitProjection, iso } from "./iso/iso-projection.ts";

function count(nodes: readonly HeroNode[]): number {
  return nodes.reduce((total, node) => total + 1 + count(node.children ?? []), 0);
}

function text(nodes: readonly HeroNode[]): string {
  return nodes.map((node) => JSON.stringify(node)).join("");
}

function entries(...lamps: LampState[]): DockEntry[] {
  const keys = ["claude", "codex", "opencode", "pi"];

  return lamps.map((lamp, index) => ({
    key: keys[index] ?? "acp:grok",
    label: `Agent ${index}`,
    lamp,
  }));
}

function assertDrawn(art: HeroArt, parts: number): void {
  const everything = text(art.body) + text(art.over ?? []) + art.silhouette.join("");

  assert.ok(count(art.body) > parts, "it drew many parts");
  assert.doesNotMatch(everything, /NaN|Infinity|undefined/);
}

test("the dock draws in every lamp state, and the lamp shows the state", () => {
  const art = dockArt(entries("ready", "update", "signed-out", "off"));

  assertDrawn(art, 150);
  assert.match(text(art.over ?? []), /"data-lamp":"ready"/);
  assert.match(text(art.over ?? []), /"data-lamp":"amber"/);
  assert.notEqual(text(art.body), text(dockArt(entries("ready", "update", "update", "off")).body));
});

test("an empty socket has no token and a seated one does", () => {
  const seated = text(dockArt(entries("ready", "ready", "ready", "ready")).body);
  const empty = text(dockArt(entries("off", "off", "off", "off")).body);

  assert.match(seated, /data-agent/);
  assert.doesNotMatch(empty, /data-agent/);
});

test("a configured ACP agent is seated with a dark lamp", () => {
  const art = dockArt(entries("idle"));

  assert.match(text(art.body), /data-agent/);
  assert.match(text(art.over ?? []), /"data-lamp":"off"/);
});

test("the dock keeps one size, and spare sockets show no mark", () => {
  const few = dockArt(entries("ready"));
  const many = dockArt(entries(...Array.from({ length: 9 }, () => "ready" as const)));

  assert.deepEqual(few.view, many.view);
  assert.ok(!text(few.body).includes('data-agent=""'));
  assert.ok(text(few.body).includes("is ready") || few.label.includes("is ready"));
  assert.ok(!few.label.includes(" is not available"));
});

test("the camera maps the origin to the centre and nearer points sort later", () => {
  const P = fitProjection(
    [
      [-10, -10, 0],
      [10, 10, 0],
    ],
    100,
    100,
    { pad: 0 },
  );
  const [x, y] = iso([0, 0, 0], P);

  assert.ok(Math.abs(x - 50) < 1e-6 && Math.abs(y - 50) < 1e-6);
  assert.ok(depthOf([10, 10, 0], P) > depthOf([-10, -10, 0], P));
  assert.ok(depthOf([0, 0, 5], P) > depthOf([0, 0, 0], P));
});
