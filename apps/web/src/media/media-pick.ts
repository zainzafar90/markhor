import { describeFailure } from "../api/markhor-api.ts";
import type { MediaLinked, MediaLinkRead, MediaRead } from "./media-api.ts";

export type MediaPicked =
  | { kind: "link"; value: MediaLinked }
  | { kind: "blob"; value: Blob }
  | { kind: "failed"; message: string };

/* a link streams; whole download is the fallback */
export async function pickMedia(
  link: MediaLinkRead | null,
  read: MediaRead,
  path: string,
): Promise<MediaPicked> {
  if (link !== null) {
    const minted = await link(path);

    if (minted.kind === "ok") {
      return { kind: "link", value: minted.value };
    }
  }

  const whole = await read(path);

  return whole.kind === "ok"
    ? { kind: "blob", value: whole.value }
    : { kind: "failed", message: describeFailure(whole) };
}
