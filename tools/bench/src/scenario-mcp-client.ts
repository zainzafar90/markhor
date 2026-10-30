import { readFile } from "node:fs/promises";
import { join } from "node:path";

import { sleep } from "./bench-stats.ts";

const CALL_TIMEOUT_MS = 60_000;
const TOKEN_WAIT_MS = 15_000;

/* the way back into Markhor that a fake agent left in a file */
export type McpHandle = { url: string; token: string };

export type ToolReply = { isError: boolean; text: string };

export async function readHandle(dir: string, chat: string): Promise<McpHandle> {
  const deadline = Date.now() + TOKEN_WAIT_MS;

  while (Date.now() < deadline) {
    const text = await readFile(join(dir, `${chat}.json`), "utf8").catch(() => "");
    const [url, token] = text.split("\n");

    if (url !== undefined && url !== "" && token !== undefined && token !== "") {
      return { url, token };
    }

    await sleep(20);
  }

  throw new Error(`no tool token appeared for chat ${chat}; is the project switch on?`);
}

function textOf(result: unknown): ToolReply {
  if (typeof result !== "object" || result === null || !("content" in result)) {
    throw new Error(`tool result has no content: ${JSON.stringify(result)}`);
  }

  const first: unknown = Array.isArray(result.content) ? result.content[0] : undefined;
  const text = typeof first === "object" && first !== null && "text" in first ? first.text : "";

  return {
    isError: "isError" in result && result.isError === true,
    text: typeof text === "string" ? text : "",
  };
}

export async function callTool(
  handle: McpHandle,
  tool: string,
  args: Record<string, unknown>,
): Promise<ToolReply> {
  const response = await fetch(handle.url, {
    method: "POST",
    headers: { Authorization: `Bearer ${handle.token}`, "Content-Type": "application/json" },
    body: JSON.stringify({
      jsonrpc: "2.0",
      id: 1,
      method: "tools/call",
      params: { name: tool, arguments: args },
    }),
    signal: AbortSignal.timeout(CALL_TIMEOUT_MS),
  });
  const body: unknown = await response.json();

  if (!response.ok || typeof body !== "object" || body === null || !("result" in body)) {
    throw new Error(`${tool}: HTTP ${response.status}: ${JSON.stringify(body).slice(0, 300)}`);
  }

  return textOf(body.result);
}

/* a call that must work; its text is the JSON the tool returned */
export async function callOk(
  handle: McpHandle,
  tool: string,
  args: Record<string, unknown>,
): Promise<unknown> {
  const reply = await callTool(handle, tool, args);

  if (reply.isError) {
    throw new Error(`${tool} refused: ${reply.text}`);
  }

  const parsed: unknown = JSON.parse(reply.text);

  return parsed;
}
