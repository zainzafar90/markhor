import type { AttachmentKind, AttachmentRef } from "../contract/attachment-contract.ts";
import type { Prepared } from "./attachment-prepare.ts";

export type TileState =
  | { kind: "preparing" }
  | { kind: "refused"; reason: string }
  | { kind: "uploading"; sent: number }
  | { kind: "waiting"; reason: string }
  | { kind: "ready" }
  | { kind: "failed"; reason: string }
  | { kind: "lost" };

export type Tile = {
  id: string;
  name: string;
  size: number;
  kind: AttachmentKind;
  mime: string;
  width: number | null;
  height: number | null;
  /* a local object URL; null: ask the server */
  preview: string | null;
  serverThumbnail: boolean;
  state: TileState;
};

export function isUploading(tile: Tile): boolean {
  return ["preparing", "uploading", "waiting"].includes(tile.state.kind);
}

/* refused, failed and lost tiles never go out */
export function isSendable(tile: Tile): boolean {
  return tile.state.kind === "ready" || isUploading(tile);
}

export function tileRef(tile: Tile): AttachmentRef {
  return {
    attachment_id: tile.id,
    name: tile.name,
    mime: tile.mime,
    kind: tile.kind,
    size: tile.size,
    width: tile.width,
    height: tile.height,
    thumbnail: tile.serverThumbnail,
  };
}

export function pendingTile(id: string, file: File): Tile {
  return {
    id,
    name: file.name || "file",
    size: file.size,
    kind: file.type.startsWith("image/") ? "image" : "file",
    mime: file.type,
    width: null,
    height: null,
    preview: null,
    serverThumbnail: false,
    state: { kind: "preparing" },
  };
}

/* the preview URL is revoked when the tile goes */
export function preparedPatch(prepared: Prepared): Partial<Tile> {
  const { body, preview } = prepared;

  return {
    name: body.name,
    size: body.size,
    kind: body.kind,
    mime: body.mime,
    width: body.width ?? null,
    height: body.height ?? null,
    preview: preview ? URL.createObjectURL(preview) : null,
    serverThumbnail: body.thumbnail !== undefined,
    state: { kind: "uploading", sent: 0 },
  };
}

export function restoredTile(ref: AttachmentRef): Tile {
  return {
    id: ref.attachment_id,
    name: ref.name,
    size: ref.size,
    kind: ref.kind,
    mime: ref.mime,
    width: ref.width,
    height: ref.height,
    preview: null,
    serverThumbnail: ref.thumbnail,
    state: { kind: "ready" },
  };
}

export function tileStateText(state: TileState): string | null {
  switch (state.kind) {
    case "preparing": {
      return "Preparing…";
    }
    case "uploading": {
      return "Uploading…";
    }
    case "waiting": {
      return `Waiting to upload · ${state.reason}`;
    }
    case "ready": {
      return null;
    }
    case "refused":
    case "failed": {
      return state.reason;
    }
    case "lost": {
      return "Upload lost, re-add the file";
    }
  }
}
