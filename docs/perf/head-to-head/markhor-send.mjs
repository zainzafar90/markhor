// usage: node markhor-send.mjs <count> "<prompt>"
// Starts <count> Claude chats in the test project on the test Markhor, sends the
// prompt to each, and reports time to first assistant text and to run end.
import { readFileSync } from "node:fs";
import { randomBytes } from "node:crypto";

const base = "http://127.0.0.1:7812";
const token = readFileSync(`${process.env.HOME}/explore/bench-apps/markhor-data/token`, "utf8").trim();
const cwd = `${process.env.HOME}/explore/bench-apps/project`;
const [count, prompt] = [Number(process.argv[2] ?? 1), process.argv[3] ?? "hello"];

function uuidV7() {
  const b = randomBytes(16);
  const ms = BigInt(Date.now());
  for (let i = 0; i < 6; i++) b[i] = Number((ms >> BigInt(8 * (5 - i))) & 0xffn);
  b[6] = (b[6] & 0x0f) | 0x70;
  b[8] = (b[8] & 0x3f) | 0x80;
  const h = b.toString("hex");
  return `${h.slice(0, 8)}-${h.slice(8, 12)}-${h.slice(12, 16)}-${h.slice(16, 20)}-${h.slice(20)}`;
}

async function call(method, path, body) {
  const res = await fetch(base + path, {
    method,
    headers: { authorization: `Bearer ${token}`, "content-type": "application/json" },
    body: body ? JSON.stringify(body) : undefined,
  });
  const text = await res.text();
  if (!res.ok) throw new Error(`${method} ${path} ${res.status} ${text.slice(0, 300)}`);
  return text ? JSON.parse(text) : null;
}

async function run(n) {
  const id = uuidV7();
  await call("POST", "/v1/conversations", { conversation_id: id, title: `bench ${n}`, cwd, harness: "claude" });
  const t0 = Date.now();
  await call("POST", `/v1/conversations/${id}/commands`, {
    command_id: uuidV7(), kind: "queue_next", text: prompt, settings: { model: null },
  });
  let first = null;
  const approved = new Set();
  for (;;) {
    await new Promise((r) => setTimeout(r, 200));
    const page = await call("GET", `/v1/conversations/${id}/blocks`);
    const blocks = page.blocks ?? [];
    for (const b of blocks) {
      if (b.kind === "approval" && (!b.status || b.status === "pending") && !approved.has(b.approval_id)) {
        approved.add(b.approval_id);
        await call("POST", `/v1/approvals/${b.approval_id}/decision`, { decision: "allow" }).catch(() => null);
      }
    }
    if (first === null && blocks.some((b) => b.kind === "assistant_text")) first = Date.now() - t0;
    const end = blocks.find((b) => b.kind === "run_status" && b.status && b.status !== "running");
    if (end) return { n, firstTextMs: first, endMs: Date.now() - t0, status: end.status };
    if (Date.now() - t0 > 300_000) return { n, firstTextMs: first, endMs: null, status: "timeout" };
  }
}

const results = await Promise.all(Array.from({ length: count }, (_, i) => run(i + 1)));
console.log(JSON.stringify(results));
