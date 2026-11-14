import { fileNameOf } from "../../agent-show/show-file-name.ts";
import { readShowFile } from "../../agent-show/show-tool-output.ts";
import type { Block } from "../../contract/run/block-contract.ts";
import type { AttachmentRef } from "../../contract/workspace/attachment-contract.ts";
import type { RootId } from "../../contract/workspace/folder-files-contract.ts";
import { stepImagesOf } from "../../transcript/step-image/step-image.ts";

export type LightboxSource =
  | { kind: "attachment"; id: string }
  | { kind: "path"; path: string }
  | { kind: "url"; url: string }
  | { kind: "file"; conversationId: string; path: string; rootId: RootId | null };

export type LightboxItem = {
  key: string;
  name: string;
  width: number | null;
  height: number | null;
  /* small copy shown while the full image loads */
  thumb: string | null;
  source: LightboxSource;
};

/* what is on screen now: cached bytes only */
export type LoadedImages = {
  sentThumb(attachmentId: string): string | null;
  keptImage(attachmentId: string): string | null;
  path(path: string): boolean;
};

export function attachmentItem(ref: AttachmentRef, thumb: string | null): LightboxItem {
  return {
    key: `att:${ref.attachment_id}`,
    name: ref.name,
    width: ref.width,
    height: ref.height,
    thumb,
    source: { kind: "attachment", id: ref.attachment_id },
  };
}

export function pathItem(path: string): LightboxItem {
  return {
    key: `path:${path}`,
    name: fileNameOf(path),
    width: null,
    height: null,
    thumb: null,
    source: { kind: "path", path },
  };
}

export function urlItem(url: string, name: string): LightboxItem {
  return {
    key: `url:${url}`,
    name,
    width: null,
    height: null,
    thumb: null,
    source: { kind: "url", url },
  };
}

export function fileItem(conversationId: string, path: string, rootId: RootId): LightboxItem {
  return {
    key: `file:${rootId ?? ""}:${path}`,
    name: fileNameOf(path),
    width: null,
    height: null,
    thumb: null,
    source: { kind: "file", conversationId, path, rootId },
  };
}

function sentItems(block: Block, loaded: LoadedImages): LightboxItem[] {
  if (block.kind !== "user_text") {
    return [];
  }

  return (block.attachments ?? []).flatMap((ref) => {
    const thumb = ref.kind === "image" ? loaded.sentThumb(ref.attachment_id) : null;

    return thumb === null ? [] : [attachmentItem(ref, thumb)];
  });
}

function toolItems(block: Block, loaded: LoadedImages): LightboxItem[] {
  if (block.kind !== "tool") {
    return [];
  }

  const shown = readShowFile(block);

  if (shown !== null) {
    return shown.files
      .filter((file) => file.kind === "image" && loaded.path(file.path))
      .map((file) => pathItem(file.path));
  }

  return stepImagesOf(block).flatMap((image) => {
    if (image.kind === "path") {
      return loaded.path(image.path) ? [pathItem(image.path)] : [];
    }

    const url = loaded.keptImage(image.ref.attachment_id);

    return url === null ? [] : [attachmentItem(image.ref, url)];
  });
}

/* transcript order; same image twice shows once */
export function lightboxItemsOf(blocks: readonly Block[], loaded: LoadedImages): LightboxItem[] {
  const found = new Map<string, LightboxItem>();

  for (const block of blocks) {
    for (const item of [...sentItems(block, loaded), ...toolItems(block, loaded)]) {
      if (!found.has(item.key)) {
        found.set(item.key, item);
      }
    }
  }

  return [...found.values()];
}

export type Opening = { items: readonly LightboxItem[]; start: number };

/* an image outside the list opens alone */
export function openingFor(items: readonly LightboxItem[], item: LightboxItem): Opening {
  const start = items.findIndex((each) => each.key === item.key);

  return start < 0 ? { items: [item], start: 0 } : { items, start };
}
