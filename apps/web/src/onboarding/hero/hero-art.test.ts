import assert from "node:assert/strict";
import { test } from "node:test";

import { dockArt } from "./dock/dock-art.ts";
import type { HeroArt } from "./hero-figure.tsx";
import type { HeroNode } from "./hero-node.ts";
import { depthOf, fitProjection, iso } from "./iso/iso-projection.ts";
import { markhorArt } from "./markhor/markhor-art.ts";

function count(nodes: readonly HeroNode[]): number {
  return nodes.reduce((total, node) => total + 1 + count(node.children ?? []), 0);
}

function text(nodes: readonly HeroNode[]): string {
  return nodes.map((node) => JSON.stringify(node)).join("");
}

function assertDrawn(art: HeroArt, parts: number): void {
  const everything = text(art.body) + text(art.over ?? []) + art.silhouette.join("");

  assert.ok(count(art.body) > parts, "it drew many parts");
  assert.doesNotMatch(everything, /NaN|Infinity|undefined/);
}

test("the markhor plaque draws many finite parts", () => {
  assertDrawn(markhorArt(), 600);
});

test("the dock draws in every lamp state, and the lamp shows the state", () => {
  const art = dockArt(["ready", "update", "signed-out", "off"]);

  assertDrawn(art, 150);
  assert.match(text(art.over ?? []), /"data-lamp":"ready"/);
  assert.match(text(art.over ?? []), /"data-lamp":"amber"/);
  assert.notEqual(text(art.body), text(dockArt(["ready", "update", "update", "off"]).body));
});

test("an empty socket has no token and a seated one does", () => {
  const seated = text(dockArt(["ready", "ready", "ready", "ready"]).body);
  const empty = text(dockArt(["off", "off", "off", "off"]).body);

  assert.match(seated, /data-agent/);
  assert.doesNotMatch(empty, /data-agent/);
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
