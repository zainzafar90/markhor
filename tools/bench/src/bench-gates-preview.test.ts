import assert from "node:assert/strict";
import { describe, it } from "node:test";

import {
  assetRatio,
  overheadMs,
  previewGates,
  type PreviewMeasured,
} from "./bench-gates-preview.ts";

function measured(overrides: Partial<PreviewMeasured> = {}): PreviewMeasured {
  return {
    load: {
      openMs: Array.from({ length: 20 }, () => 180),
      signInMs: Array.from({ length: 100 }, () => 12),
      direct: Array.from({ length: 100 }, () => 1),
      viaGateway: Array.from({ length: 100 }, () => 2),
      assets: {
        directMs: Array.from({ length: 9 }, () => 100),
        gatewayMs: Array.from({ length: 9 }, () => 105),
      },
      echo: {
        directMs: Array.from({ length: 100 }, () => 0.2),
        gatewayMs: Array.from({ length: 100 }, () => 0.6),
      },
    },
    host: {
      scan: {
        wallMs: Array.from({ length: 15 }, () => 90),
        cpuMsEach: 4,
        toolCpuMsEach: 12,
        processes: 200,
      },
      idle: { seconds: 5, cpuMs: 0, sockets: 1, children: 0 },
      memory: { growthKib: 3_000, connections: 100 },
    },
    ...overrides,
  };
}

const failing = (overrides: Partial<PreviewMeasured>): string[] =>
  previewGates(measured(overrides))
    .filter((gate) => !gate.pass)
    .map((gate) => gate.name);

describe("S40 preview gates", () => {
  it("a run inside every budget passes every gate", () => {
    assert.deepEqual(failing({}), []);
  });

  it("slow sign-ins fail on the 95th percentile, not on the mean", () => {
    const base = measured();
    const signInMs = [
      ...Array.from({ length: 90 }, () => 10),
      ...Array.from({ length: 10 }, () => 400),
    ];

    assert.equal(failing({ load: { ...base.load, signInMs } }).length, 1);
  });

  it("no samples fail instead of passing on nothing", () => {
    const base = measured();

    assert.ok(failing({ load: { ...base.load, signInMs: [] } }).length >= 1);
    assert.ok(failing({ load: { ...base.load, viaGateway: [] } }).length >= 1);
  });

  it("overhead is the gap between the two paths, so a slow dev server alone does not fail it", () => {
    const slowBoth = Array.from({ length: 100 }, () => 80);
    const base = measured();

    assert.equal(overheadMs(slowBoth, slowBoth), 0);
    assert.deepEqual(
      failing({ load: { ...base.load, direct: slowBoth, viaGateway: slowBoth } }),
      [],
    );
  });

  it("a gateway that adds 6 ms to a request or an echo fails", () => {
    const base = measured();
    const viaGateway = Array.from({ length: 100 }, () => 7);
    const gatewayMs = Array.from({ length: 100 }, () => 6.5);

    assert.equal(failing({ load: { ...base.load, viaGateway } }).length, 1);
    assert.equal(
      failing({ load: { ...base.load, echo: { ...base.load.echo, gatewayMs } } }).length,
      1,
    );
  });

  it("assets more than 10% slower through the gateway fail", () => {
    const base = measured();

    const slower = {
      directMs: Array.from({ length: 9 }, () => 100),
      gatewayMs: Array.from({ length: 9 }, () => 112),
    };

    assert.equal(failing({ load: { ...base.load, assets: slower } }).length, 1);
  });

  it("one noisy asset round does not fail the median", () => {
    const base = measured();
    const directMs = Array.from({ length: 9 }, () => 100);
    const gatewayMs = [105, 105, 105, 105, 105, 105, 105, 300, 105];

    assert.equal(assetRatio(directMs, gatewayMs), 1.05);
    assert.deepEqual(failing({ load: { ...base.load, assets: { directMs, gatewayMs } } }), []);
  });

  it("a slow scan and a costly scan fail separately", () => {
    const base = measured();
    const slow = { ...base.host.scan, wallMs: Array.from({ length: 15 }, () => 200) };
    const costly = { ...base.host.scan, toolCpuMsEach: 40 };

    assert.equal(failing({ host: { ...base.host, scan: slow } }).length, 1);
    assert.equal(failing({ host: { ...base.host, scan: costly } }).length, 1);
  });

  it("an idle server with a second listener, a child process or busy cpu fails", () => {
    const base = measured();

    for (const idle of [
      { ...base.host.idle, sockets: 2 },
      { ...base.host.idle, children: 1 },
      { ...base.host.idle, cpuMs: 60 },
    ]) {
      assert.equal(failing({ host: { ...base.host, idle } }).length, 1, JSON.stringify(idle));
    }
  });

  it("gateway memory is allowed 4 MiB plus 64 KiB for each connection", () => {
    const base = measured();
    const allowed = 4 * 1024 + 100 * 64;

    assert.deepEqual(
      failing({ host: { ...base.host, memory: { growthKib: allowed, connections: 100 } } }),
      [],
    );
    assert.equal(
      failing({ host: { ...base.host, memory: { growthKib: allowed + 1, connections: 100 } } })
        .length,
      1,
    );
  });
});
