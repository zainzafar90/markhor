/* S18 helpers: a sleep-like proxy and API calls */
import { randomUUID } from "node:crypto";
import { createConnection, createServer } from "node:net";

/* sleep: old sockets go silent, reset when used */
export async function startSleepProxy(targetPort) {
  const sockets = new Set();
  const server = createServer((client) => {
    const upstream = createConnection({ host: "127.0.0.1", port: targetPort });
    const pair = { client, upstream, frozen: false };

    client.on("data", (chunk) => {
      if (pair.frozen) {
        upstream.destroy();
        client.resetAndDestroy();
        return;
      }

      upstream.write(chunk);
    });
    upstream.on("data", (chunk) => pair.frozen || client.write(chunk));
    client.on("close", () => upstream.destroy());
    upstream.on("close", () => client.destroy());
    client.on("error", () => upstream.destroy());
    upstream.on("error", () => client.destroy());
    sockets.add(pair);
  });

  await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));

  return {
    origin: `http://127.0.0.1:${server.address().port}`,
    sleep() {
      sockets.forEach((pair) => {
        pair.frozen = true;
      });
    },
    close() {
      sockets.forEach((pair) => pair.client.destroy());
      server.close();
    },
  };
}

function uuidV7() {
  const time = Date.now().toString(16).padStart(12, "0");
  const rest = randomUUID().replaceAll("-", "");

  return `${time.slice(0, 8)}-${time.slice(8)}-7${rest.slice(13, 16)}-${rest.slice(16, 20)}-${rest.slice(20)}`;
}

async function call(server, method, path, body) {
  const response = await fetch(`${server.origin}${path}`, {
    method,
    headers: { Authorization: `Bearer ${server.token}`, "Content-Type": "application/json" },
    body: body === undefined ? undefined : JSON.stringify(body),
    signal: AbortSignal.timeout(15_000),
  });
  const text = await response.text();

  if (!response.ok) {
    throw new Error(`${method} ${path}: HTTP ${response.status}: ${text.slice(0, 200)}`);
  }

  return JSON.parse(text);
}

export async function newChat(server, title) {
  const id = uuidV7();

  await call(server, "POST", "/v1/conversations", { conversation_id: id, title, harness: "fake" });
  return id;
}

export async function send(server, chat, text) {
  const body = { command_id: uuidV7(), kind: "queue_next", text, settings: { model: null } };

  await call(server, "POST", `/v1/conversations/${chat}/commands`, body);
}

export async function decide(server, approvalId) {
  await call(server, "POST", `/v1/approvals/${approvalId}/decision`, { decision: "allow" });
}

export async function watchEvent(server, type) {
  const head = await call(server, "GET", "/v1/environment");
  const response = await fetch(`${server.origin}/v1/events?after=${head.seq}`, {
    headers: { Authorization: `Bearer ${server.token}`, Accept: "text/event-stream" },
  });
  const reader = response.body.getReader();
  const decoder = new TextDecoder();
  let buffer = "";

  while (true) {
    const { value, done } = await reader.read();

    if (done) {
      throw new Error(`event stream ended before ${type}`);
    }

    buffer += decoder.decode(value, { stream: true });

    for (const line of buffer.split("\n")) {
      if (line.startsWith("data:") && line.includes(`"type":"${type}"`)) {
        void reader.cancel();
        return { at: Date.now(), event: JSON.parse(line.slice(5)) };
      }
    }

    buffer = buffer.slice(buffer.lastIndexOf("\n") + 1);
  }
}
