import assert from "node:assert/strict";
import { afterEach, test } from "node:test";

import { OpenVsxError } from "./openvsx-error.ts";
import { fetchCapped } from "./openvsx-fetch.ts";
import { parseChecksum, sha256Hex } from "./openvsx-install.ts";
import { parseSearch, searchThemes } from "./openvsx-search.ts";

const real = globalThis.fetch;
const OK = "https://open-vsx.org/api/x";

function stub(impl: typeof fetch): void {
  globalThis.fetch = impl;
}

afterEach(() => {
  globalThis.fetch = real;
});

test("a body over the cap is refused", async () => {
  stub(async () => new Response(new Uint8Array(2000)));
  await assert.rejects(fetchCapped(OK, 1000, 1000), /more data than is safe/);
});

test("a declared length over the cap is refused", async () => {
  stub(async () => new Response("x", { headers: { "content-length": "5000" } }));
  await assert.rejects(fetchCapped(OK, 1000, 1000), /more data than is safe/);
});

test("other hosts and plain http are refused without a request", async () => {
  let calls = 0;

  stub(async () => {
    calls += 1;
    return new Response("x");
  });

  for (const url of [
    "https://evil.example/a",
    "http://open-vsx.org/a",
    "https://open-vsx.org.evil.example/a",
  ]) {
    await assert.rejects(fetchCapped(url, 10, 1000), /not on open-vsx.org/);
  }

  assert.equal(calls, 0);
});

test("offline gives a clear message", async () => {
  stub(async () => {
    throw new TypeError("Failed to fetch");
  });
  await assert.rejects(fetchCapped(OK, 10, 1000), /Could not reach open-vsx.org/);
});

test("a slow server gives a timeout message", async () => {
  stub(
    (_url, init) =>
      new Promise((_resolve, reject) => {
        init?.signal?.addEventListener("abort", () => reject(init.signal?.reason));
      }),
  );
  /* Node unrefs timeout timers; keep the loop alive */
  const keep = setTimeout(() => undefined, 1000);

  await assert.rejects(fetchCapped(OK, 10, 20), /took too long/);
  clearTimeout(keep);
});

test("a cancel by the caller stays an abort, not a message", async () => {
  const controller = new AbortController();

  stub(
    (_url, init) =>
      new Promise((_resolve, reject) => {
        init?.signal?.addEventListener("abort", () => reject(init.signal?.reason));
      }),
  );

  const pending = fetchCapped(OK, 10, 5000, controller.signal);

  controller.abort();
  await assert.rejects(pending, (error: unknown) => !(error instanceof OpenVsxError));
});

test("an error status is reported", async () => {
  stub(async () => new Response("no", { status: 503 }));
  await assert.rejects(fetchCapped(OK, 10, 1000), /status 503/);
});

const item = (over: Record<string, unknown> = {}) => ({
  namespace: "pub",
  name: "night",
  displayName: "Night",
  downloadCount: 42,
  files: { download: "https://open-vsx.org/a.vsix", sha256: "https://open-vsx.org/a.sha256" },
  ...over,
});

test("search results keep only well-formed open-vsx.org entries", () => {
  const body = JSON.stringify({
    extensions: [
      item(),
      item({
        files: { download: "https://evil.example/a.vsix", sha256: "https://open-vsx.org/s" },
      }),
      item({ namespace: "" }),
      "junk",
    ],
  });
  const list = parseSearch(new TextEncoder().encode(body));

  assert.deepEqual(
    list.map((each) => each.id),
    ["pub.night"],
  );
  assert.equal(list[0]?.downloads, 42);
});

test("an unreadable search answer is a clear error", () => {
  assert.throws(() => parseSearch(new TextEncoder().encode("<html>")), /cannot read/);
  assert.throws(() => parseSearch(new TextEncoder().encode("{}")), /cannot read/);
});

test("a blank search makes no request", async () => {
  let calls = 0;

  stub(async () => {
    calls += 1;
    return new Response("{}");
  });
  assert.deepEqual(await searchThemes("   "), []);
  assert.equal(calls, 0);
});

test("a search sends one Themes query", async () => {
  let seen = "";

  stub(async (url) => {
    seen = String(url);
    return new Response(JSON.stringify({ extensions: [item()] }));
  });

  const list = await searchThemes("night & day");

  assert.equal(list.length, 1);
  assert.match(seen, /category=Themes/);
  assert.match(seen, /query=night\+%26\+day/);
});

test("checksum text is parsed and compared", async () => {
  const hash = await sha256Hex(new TextEncoder().encode("abc"));

  assert.equal(hash, "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
  assert.equal(parseChecksum(new TextEncoder().encode(`${hash.toUpperCase()}  a.vsix\n`)), hash);
  assert.throws(() => parseChecksum(new TextEncoder().encode("nope")), /unreadable checksum/);
});
