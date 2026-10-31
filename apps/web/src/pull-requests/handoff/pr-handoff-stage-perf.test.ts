import assert from "node:assert/strict";
import { test } from "node:test";

import { registerUpdater } from "../../composer/composer-insert.ts";
import { buildAddressReview } from "./pr-handoff-address-review.ts";
import { comment, header, thread } from "./pr-handoff-fixture.ts";
import { stageHandoff } from "./pr-handoff-stage.ts";

const RUNS = 9;
const MAX_CALIBRATION_MULTIPLE = 25;

function calibrate(): number {
  let checksum = 0;

  for (let index = 0; index < 1_000_000; index += 1) {
    checksum = (Math.imul(checksum, 33) ^ index) >>> 0;
  }

  return checksum;
}

test("staging 20 threads with 10 comments stays within the calibrated staging budget", (context) => {
  const threads = Array.from({ length: 20 }, (_, index) =>
    thread(
      `t${index}`,
      Array.from({ length: 10 }, (_item, at) => comment(`comment ${at} ${"word ".repeat(150)}`)),
    ),
  );
  let text = "my notes";
  const stop = registerUpdater("chat-perf-calibrated", (change) => {
    text = change(text);
  });

  context.after(stop);

  const stage = (): void => {
    assert.deepEqual(
      stageHandoff("chat-perf-calibrated", "address-review", buildAddressReview(header(), threads)),
      { kind: "staged" },
    );
  };
  const checksum = calibrate();

  calibrate();
  stage();
  stage();

  let fastestStage = Infinity;
  let fastestCalibration = Infinity;

  for (let run = 0; run < RUNS; run += 1) {
    const calibrationStart = performance.now();
    const actual = calibrate();
    const calibrationTime = performance.now() - calibrationStart;
    const stagingStart = performance.now();

    stage();

    fastestStage = Math.min(fastestStage, performance.now() - stagingStart);
    fastestCalibration = Math.min(fastestCalibration, calibrationTime);

    assert.equal(actual, checksum);
  }

  context.diagnostic(`staging ${fastestStage}ms; calibration ${fastestCalibration}ms`);

  assert.ok(fastestCalibration > 0);
  assert.ok(
    fastestStage <= fastestCalibration * MAX_CALIBRATION_MULTIPLE,
    `staging ${fastestStage}ms exceeds ${MAX_CALIBRATION_MULTIPLE}× calibration ${fastestCalibration}ms`,
  );
  assert.ok(text.startsWith("my notes\n\n<!-- markhor-handoff:address-review -->"));
});
