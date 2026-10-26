export type DiagramTheme = {
  /* equal signatures draw equal pictures; part of the cache key */
  signature: string;
  dark: boolean;
  vars: Record<string, string>;
};

export type FrameRequest = { type: "render"; id: number; source: string; theme: DiagramTheme };

export type FrameReply =
  | { type: "ready" }
  /* the frame could not start its engine */
  | { type: "gone"; reason: string }
  | { type: "done"; id: number; svg: string }
  | { type: "failed"; id: number; reason: string };

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

/* the frame is untrusted; only exact shapes pass */
export function parseFrameReply(data: unknown): FrameReply | null {
  if (!isRecord(data)) {
    return null;
  }

  if (data["type"] === "ready") {
    return { type: "ready" };
  }

  if (data["type"] === "gone" && typeof data["reason"] === "string") {
    return { type: "gone", reason: data["reason"].slice(0, 200) };
  }

  const id = data["id"];

  if (typeof id !== "number") {
    return null;
  }

  if (data["type"] === "done" && typeof data["svg"] === "string") {
    return { type: "done", id, svg: data["svg"] };
  }

  if (data["type"] === "failed" && typeof data["reason"] === "string") {
    return { type: "failed", id, reason: data["reason"].slice(0, 200) };
  }

  return null;
}
