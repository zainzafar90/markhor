import assert from "node:assert/strict";
import { test } from "node:test";

import { DARK_THEME, LIGHT_THEME } from "../../theme/theme-builtins.ts";
import { dockBase, dockLed, dockToken } from "./agent-dock.ts";
import { rackBase, rackCard } from "./done-card-rack.ts";
import { inkOf } from "./look-monitor-screen.ts";
import { lookMonitor } from "./look-monitor.ts";
import { lookTile } from "./look-tile.ts";
import { machineLaptop } from "./machine-laptop.ts";
import { machineMiniPc } from "./machine-minipc.ts";
import { machineRack } from "./machine-rack.ts";
import { cabinetBase, cabinetDrawer, drawerSlide } from "./project-cabinet.ts";
import { parseSvg, type SvgNode } from "./svg-markup.ts";
import { welcomePlaque } from "./welcome-plaque.ts";

const SIZE = { w: 240, h: 200 };

function count(nodes: readonly SvgNode[]): number {
  return nodes.reduce(
    (total, node) =>
      total +
      1 +
      count(node.children.filter((child): child is SvgNode => typeof child !== "string")),
    0,
  );
}

/* every builder must draw real, finite geometry that parses back whole */
function assertDrawn(markup: string): void {
  assert.ok(markup.length > 200, "it drew something");
  assert.doesNotMatch(markup, /NaN|Infinity|undefined/);
  assert.ok(count(parseSvg(markup)) > 10, "it parses into elements");
}

test("the Look objects draw", () => {
  const night = { kind: "one", ink: inkOf(DARK_THEME) } as const;
  const split = { kind: "split", left: inkOf(DARK_THEME), right: inkOf(LIGHT_THEME) } as const;

  assertDrawn(lookMonitor(night, "a", SIZE).body);
  assertDrawn(lookMonitor(split, "b", SIZE).body);

  for (const roundness of ["sharp", "soft", "round"] as const) {
    assertDrawn(lookTile(roundness, SIZE).body);
  }
});

test("the three machines draw in every look", () => {
  assertDrawn(machineLaptop(true, SIZE).body);
  assertDrawn(machineLaptop(false, SIZE).body);
  assertDrawn(machineMiniPc(true, SIZE).body);
  assertDrawn(machineMiniPc(false, SIZE).body);

  for (const look of ["awake", "checking", "dark"] as const) {
    assertDrawn(machineRack(look, SIZE).body);
  }
});

test("a machine being asked blinks its lights, and a steady one does not", () => {
  assert.match(machineRack("checking", SIZE).body, /data-pulse/);
  assert.doesNotMatch(machineRack("awake", SIZE).body, /data-pulse/);
});

test("the dock draws its base, and a token and a light for each socket", () => {
  assertDrawn(dockBase(SIZE));

  for (const index of [0, 1, 2, 3]) {
    assertDrawn(dockToken(SIZE, index, "claude", true));
    assert.match(dockLed(SIZE, index), /var\(--tone-green\)/);
  }
});

test("the cabinet and its drawer draw, and the drawer slides a real distance", () => {
  assertDrawn(cabinetBase(SIZE));
  assertDrawn(cabinetDrawer(SIZE));

  const [x, y] = drawerSlide(SIZE);

  assert.ok(Math.hypot(x, y) > 5);
});

test("the rack draws empty, with a card, and the card names no agent it does not know", () => {
  assertDrawn(rackBase(SIZE, 0));
  assertDrawn(rackBase(SIZE, 1));
  assertDrawn(rackCard(SIZE, "codex"));
  assert.doesNotMatch(rackCard(SIZE, null), /d97757/);
});

test("the welcome plaque draws", () => {
  assertDrawn(welcomePlaque(SIZE).body);
});
