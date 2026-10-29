import assert from "node:assert/strict";
import { test } from "node:test";

import { formatBytes, sizeLabel, totalSizeLabel } from "./worktree-size.ts";

test("bytes read in the largest fitting unit", () => {
  assert.equal(formatBytes(512), "512 B");
  assert.equal(formatBytes(1536), "1.5 KB");
  assert.equal(formatBytes(420 * 1024 * 1024), "420 MB");
  assert.equal(formatBytes(3.2 * 1024 ** 3), "3.2 GB");
});

test("a capped measurement shows a tilde, an unmeasured one says unknown", () => {
  assert.equal(sizeLabel({ size_bytes: 2048, size_approx: true }), "~2.0 KB");
  assert.equal(sizeLabel({ size_bytes: 2048 }), "2.0 KB");
  assert.equal(sizeLabel({ size_bytes: null }), "size unknown");
});

test("the total says when some sizes are missing", () => {
  assert.equal(totalSizeLabel([{ size_bytes: 1024 }, { size_bytes: 1024 }]), "2.0 KB");
  assert.equal(totalSizeLabel([{ size_bytes: 1024 }, { size_bytes: null }]), "1.0 KB+");
  assert.equal(totalSizeLabel([{ size_bytes: null }]), null);
});
