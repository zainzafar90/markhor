import { connect, type Socket } from "node:net";

import { sleep, timed } from "./bench-stats.ts";
import { closeSlot, gatewayGet, openSlot, signIn, type Slot } from "./scenario-preview-api.ts";
import type { PreviewSizes } from "./bench-sizes-preview.ts";
import type { PreviewWorld } from "./scenario-preview-setup.ts";

const CONCURRENCY = 6;
const ASSETS = 200;
/* past the server's one-second scan cache, so each open does a fresh scan */
const SCAN_COOLDOWN_MS = 1_100;
const ECHO = Buffer.from("hmr:update:0123456789");

export type PreviewLoad = {
  openMs: number[];
  signInMs: number[];
  direct: number[];
  viaGateway: number[];
  assets: { directMs: number; gatewayMs: number };
  echo: { directMs: number[]; gatewayMs: number[] };
};

/* open the slot, sign in, first byte: what a person waits for with a fresh scan */
async function openCycles(world: PreviewWorld, count: number): Promise<number[]> {
  const samples: number[] = [];

  for (let each = 0; each < count; each += 1) {
    await sleep(SCAN_COOLDOWN_MS);

    samples.push(
      await timed(async () => {
        const slot = await openSlot(world.server, world.chat, world.dev.port);
        const cookie = await signIn(world.server, world.chat, slot);

        await gatewayGet(slot, "/", cookie);
        await closeSlot(world.server, world.chat, slot);
      }),
    );
  }

  return samples;
}

/* a new ticket, the redirect, and the first upstream byte on an open slot */
async function signInCycles(world: PreviewWorld, slot: Slot, count: number): Promise<number[]> {
  const samples: number[] = [];

  for (let each = 0; each < count; each += 1) {
    samples.push(
      await timed(async () => {
        const cookie = await signIn(world.server, world.chat, slot);

        await gatewayGet(slot, "/", cookie);
      }),
    );
  }

  return samples;
}

async function direct(port: number, path: string): Promise<void> {
  const reply = await fetch(`http://127.0.0.1:${port}${path}`);

  await reply.arrayBuffer();
}

/* alternating, so drift hits both the same */
async function overhead(world: PreviewWorld, slot: Slot, cookie: string, count: number) {
  const plain: number[] = [];
  const through: number[] = [];

  for (let each = 0; each < count; each += 1) {
    plain.push(await timed(() => direct(world.dev.port, "/")));
    through.push(await timed(() => gatewayGet(slot, "/", cookie)));
  }

  return { plain, through };
}

/* one lane takes the next asset until all are loaded */
async function lane(
  cursor: { next: number },
  fetchOne: (index: number) => Promise<unknown>,
): Promise<void> {
  for (let index = cursor.next++; index < ASSETS; index = cursor.next++) {
    await fetchOne(index);
  }
}

function allAssets(fetchOne: (index: number) => Promise<unknown>): Promise<number> {
  const cursor = { next: 0 };

  return timed(async () => {
    await Promise.all(Array.from({ length: CONCURRENCY }, () => lane(cursor, fetchOne)));
  });
}

function median(values: number[]): number {
  return values.toSorted((a, b) => a - b)[Math.floor(values.length / 2)] ?? Number.NaN;
}

/* the median of several rounds, direct against through the gateway */
async function assetLoad(world: PreviewWorld, slot: Slot, cookie: string, rounds: number) {
  const plain: number[] = [];
  const through: number[] = [];

  for (let each = 0; each < rounds; each += 1) {
    plain.push(await allAssets((index) => direct(world.dev.port, `/asset/${index}.js`)));
    through.push(await allAssets((index) => gatewayGet(slot, `/asset/${index}.js`, cookie)));
  }

  return { directMs: median(plain), gatewayMs: median(through) };
}

function upgradeRequest(port: number, cookie: string | null): string {
  const lines = [
    "GET /?token=bench HTTP/1.1",
    `Host: 127.0.0.1:${port}`,
    "Connection: Upgrade",
    "Upgrade: websocket",
    "Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==",
    "Sec-WebSocket-Version: 13",
  ];

  return `${[...lines, ...(cookie === null ? [] : [`Cookie: ${cookie}`])].join("\r\n")}\r\n\r\n`;
}

function next(socket: Socket): Promise<Buffer> {
  return new Promise((resolve, reject) => {
    socket.once("data", resolve);
    socket.once("error", reject);
  });
}

/* the echo round trip after the 101, raw bytes either way */
async function echoTimes(port: number, cookie: string | null, count: number): Promise<number[]> {
  const socket = connect(port, "127.0.0.1");

  await new Promise<void>((resolve) => socket.once("connect", resolve));
  socket.write(upgradeRequest(port, cookie));

  const head = (await next(socket)).toString();

  if (!head.startsWith("HTTP/1.1 101")) {
    socket.destroy();
    throw new Error(`the upgrade was refused: ${head.split("\r\n")[0]}`);
  }

  const samples: number[] = [];

  for (let each = 0; each < count; each += 1) {
    samples.push(
      await timed(async () => {
        const echoed = next(socket);

        socket.write(ECHO);
        await echoed;
      }),
    );
  }

  socket.destroy();
  return samples;
}

export async function measureLoad(world: PreviewWorld, sizes: PreviewSizes): Promise<PreviewLoad> {
  console.log("bench: S40 preview open");

  const openMs = await openCycles(world, sizes.openCycles);
  const slot = await openSlot(world.server, world.chat, world.dev.port);

  console.log("bench: S40 preview sign-in and overhead");

  const signInMs = await signInCycles(world, slot, sizes.signInCycles);
  const cookie = await signIn(world.server, world.chat, slot);
  const { plain, through } = await overhead(world, slot, cookie, sizes.overheadRequests);
  const assets = await assetLoad(world, slot, cookie, sizes.assetRounds);

  console.log("bench: S40 preview tunnel");

  const echo = {
    directMs: await echoTimes(world.dev.port, null, sizes.echoSamples),
    gatewayMs: await echoTimes(slot.gatewayPort, cookie, sizes.echoSamples),
  };

  await closeSlot(world.server, world.chat, slot);

  return { openMs, signInMs, direct: plain, viaGateway: through, assets, echo };
}
