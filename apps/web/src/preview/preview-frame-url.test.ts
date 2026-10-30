import assert from "node:assert/strict";
import { test } from "node:test";

import { previewFrameUrl, type PageOrigin } from "./preview-frame-url.ts";

const PAGE: PageOrigin = { protocol: "http:", hostname: "100.64.0.9", port: "7420" };
const ENTER = "/__markhor/enter?ticket=0123456789abcdef0123456789abcdef";

test("the frame loads from the gateway port on the host the page was reached by", () => {
  assert.deepEqual(previewFrameUrl(PAGE, { gateway_port: 41233, enter_path: ENTER }), {
    kind: "ok",
    url: `http://100.64.0.9:41233${ENTER}`,
  });
  assert.deepEqual(
    previewFrameUrl({ ...PAGE, hostname: "[fd7a::1]" }, { gateway_port: 41233, enter_path: ENTER }),
    { kind: "ok", url: `http://[fd7a::1]:41233${ENTER}` },
  );
});

test("a preview is never framed from the page's own origin where the token lives", () => {
  const own = previewFrameUrl(PAGE, { gateway_port: 7420, enter_path: ENTER });
  const implied = previewFrameUrl({ ...PAGE, port: "" }, { gateway_port: 80, enter_path: ENTER });

  assert.equal(own.kind, "refused");
  assert.equal(implied.kind, "refused");
});

test("a ticket from a server that still uses the zenro path is framed", () => {
  const old = "/__zenro/enter?ticket=0123456789abcdef0123456789abcdef";

  assert.equal(previewFrameUrl(PAGE, { gateway_port: 41233, enter_path: old }).kind, "ok");
});

test("ports outside the gateway's range are refused", () => {
  for (const gateway_port of [0, 80, 1023, 65536, 1.5, -1]) {
    assert.equal(previewFrameUrl(PAGE, { gateway_port, enter_path: ENTER }).kind, "refused");
  }
});

test("a sign-in path that could leave the gateway or carry markup is refused", () => {
  for (const enter_path of [
    "//evil.example/__markhor/enter?ticket=0123456789abcdef0123456789abcdef",
    "http://evil.example/",
    "/__markhor/enter?ticket=short",
    "/other",
    `${ENTER}&x=1`,
    "",
  ]) {
    assert.equal(previewFrameUrl(PAGE, { gateway_port: 41233, enter_path }).kind, "refused");
  }
});

test("a page served over https cannot frame the plain http gateway", () => {
  const secure = previewFrameUrl(
    { ...PAGE, protocol: "https:" },
    { gateway_port: 41233, enter_path: ENTER },
  );

  assert.equal(secure.kind, "refused");
});
