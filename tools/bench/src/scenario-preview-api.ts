import { call } from "./bench-api.ts";
import type { ZenroServer } from "./bench-server.ts";

export type Slot = { slot: number; gatewayPort: number; upstreamPort: number };

function field(value: unknown, name: string): unknown {
  return typeof value === "object" && value !== null ? Reflect.get(value, name) : undefined;
}

function numberAt(value: unknown, name: string): number {
  const found = field(value, name);

  if (typeof found !== "number") {
    throw new Error(`expected a number at ${name} in ${JSON.stringify(value)}`);
  }

  return found;
}

function stringAt(value: unknown, name: string): string {
  const found = field(value, name);

  if (typeof found !== "string") {
    throw new Error(`expected a string at ${name} in ${JSON.stringify(value)}`);
  }

  return found;
}

export function chatPath(chat: string, tail: string): string {
  return `/v1/conversations/${chat}/preview/${tail}`;
}

export async function listedPorts(server: ZenroServer, chat: string): Promise<number[]> {
  const reply = await call(server, "GET", chatPath(chat, "servers"));
  const servers = field(reply, "servers");

  return Array.isArray(servers) ? servers.map((each) => numberAt(each, "port")) : [];
}

/* confirmed: true opens a server this chat did not start */
export async function openSlot(
  server: ZenroServer,
  chat: string,
  port: number,
  confirmed = false,
): Promise<Slot> {
  const reply = await call(server, "POST", chatPath(chat, "slots"), { port, confirmed });
  const slot = field(reply, "slot");

  return {
    slot: numberAt(slot, "slot"),
    gatewayPort: numberAt(slot, "gateway_port"),
    upstreamPort: numberAt(slot, "upstream_port"),
  };
}

export async function closeSlot(server: ZenroServer, chat: string, slot: Slot): Promise<void> {
  await call(server, "POST", chatPath(chat, `slots/${slot.slot}/close`), {});
}

/* ticket, then the gateway's enter page: the slot's cookie */
export async function signIn(server: ZenroServer, chat: string, slot: Slot): Promise<string> {
  const ticket = await call(server, "POST", chatPath(chat, `slots/${slot.slot}/ticket`), {
    path: "/",
  });
  const enter = await fetch(
    `http://127.0.0.1:${slot.gatewayPort}${stringAt(ticket, "enter_path")}`,
    {
      redirect: "manual",
    },
  );
  const cookie = enter.headers.getSetCookie()[0]?.split(";")[0];

  if (enter.status !== 302 || cookie === undefined) {
    throw new Error(`the gateway did not sign in: HTTP ${enter.status}`);
  }

  return cookie;
}

/* a GET through the gateway, resolved at the first byte of the reply */
export async function gatewayGet(slot: Slot, path: string, cookie: string): Promise<number> {
  const reply = await fetch(`http://127.0.0.1:${slot.gatewayPort}${path}`, {
    headers: { Cookie: cookie },
  });

  await reply.arrayBuffer();
  return reply.status;
}
