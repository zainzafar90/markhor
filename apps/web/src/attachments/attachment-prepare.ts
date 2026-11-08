import {
  MAX_NAME_CHARS,
  type NewAttachment,
} from "../contract/workspace/attachment-contract.ts";
import { classifyFile, imageOnlyName, jpegName } from "./attachment-kind.ts";
import { processImage, shrinkImage } from "./attachment-image-client.ts";
import { checkLimits, INLINE_IMAGE_BYTES, MAX_SHRINK_SOURCE_BYTES } from "./attachment-limits.ts";
import {
  HEADER_BYTES,
  MAX_DECODE_PIXELS,
  readHeicSize,
  readImageSize,
  tooManyPixels,
  type ImageSize,
} from "./image-header.ts";

export type Prepared = { body: NewAttachment; blob: Blob; preview: Blob | null };

export type PrepareResult = { ok: true; prepared: Prepared } | { ok: false; reason: string };

/* bounds HEIC decode memory, as T3 does */
const MAX_HEIC_SOURCE_BYTES = 50 * 1024 * 1024;

const TOO_BIG = `It is over ${MAX_DECODE_PIXELS / 1_000_000} MP, too large to process here.`;

/* the server refuses control characters */
export function cleanName(name: string, fallback: string): string {
  const printable = [...name]
    .filter((char) => !/\p{Cc}/u.test(char))
    .join("")
    .trim();

  return [...(printable || fallback)].slice(0, MAX_NAME_CHARS).join("");
}

async function toBase64(blob: Blob): Promise<string> {
  const bytes = new Uint8Array(await blob.arrayBuffer());
  let binary = "";

  for (let index = 0; index < bytes.length; index += 0x8000) {
    binary += String.fromCharCode(...bytes.subarray(index, index + 0x8000));
  }

  return btoa(binary);
}

async function header(file: Blob): Promise<Uint8Array> {
  return new Uint8Array(await file.slice(0, HEADER_BYTES).arrayBuffer());
}

async function asImage(
  blob: Blob,
  base: Omit<NewAttachment, "width" | "height" | "thumbnail" | "kind">,
  size: ImageSize,
): Promise<Prepared> {
  const made = await processImage(blob, false);
  const thumbnail = made.ok ? made.thumbnail : null;

  return {
    body: {
      ...base,
      kind: "image",
      width: size.width,
      height: size.height,
      ...(thumbnail && { thumbnail: await toBase64(thumbnail) }),
    },
    blob,
    preview: thumbnail,
  };
}

type Made = Awaited<ReturnType<typeof processImage>>;

async function asJpeg(
  made: Made,
  file: File,
  id: string,
  staged: readonly { size: number }[],
  fallback: string,
): Promise<PrepareResult> {
  if (!made.ok || made.converted === null) {
    return { ok: false, reason: made.ok ? "The image could not be converted." : made.reason };
  }

  const jpeg = made.converted;
  const limit = checkLimits({ kind: "image", size: jpeg.size }, staged);

  if (!limit.ok) {
    return limit;
  }

  const body: NewAttachment = {
    attachment_id: id,
    name: cleanName(jpegName(file.name), fallback),
    mime: "image/jpeg",
    kind: "image",
    size: jpeg.size,
    width: made.width,
    height: made.height,
    ...(made.thumbnail && { thumbnail: await toBase64(made.thumbnail) }),
  };

  return { ok: true, prepared: { body, blob: jpeg, preview: made.thumbnail } };
}

async function fromHeic(
  file: File,
  id: string,
  staged: readonly { size: number }[],
): Promise<PrepareResult> {
  if (file.size > MAX_HEIC_SOURCE_BYTES) {
    return { ok: false, reason: "This HEIC photo is too large to convert here." };
  }

  const size = readHeicSize(await header(file));

  if (size === null || tooManyPixels(size)) {
    return { ok: false, reason: size === null ? "This HEIC file could not be read." : TOO_BIG };
  }

  return asJpeg(await processImage(file, true), file, id, staged, "photo.jpg");
}

/* animated gifs would flatten, so they are refused */
function canShrink(intake: ReturnType<typeof classifyFile>, bytes: number): boolean {
  return (
    intake.kind === "image" &&
    intake.mime !== "image/gif" &&
    bytes > INLINE_IMAGE_BYTES &&
    bytes <= MAX_SHRINK_SOURCE_BYTES
  );
}

/* checks size and pixels before any decode */
export async function prepareAttachment(
  file: File,
  id: string,
  staged: readonly { size: number }[],
  now: number,
): Promise<PrepareResult> {
  const intake = classifyFile(file);

  if (intake.kind === "heic") {
    return fromHeic(file, id, staged);
  }

  const kind = intake.kind === "image" ? "image" : "file";
  const shrink = canShrink(intake, file.size);
  /* shrunk images are checked at real size */
  const limit = checkLimits({ kind, size: shrink ? 1 : file.size }, staged);

  if (!limit.ok) {
    return limit;
  }

  const mime: string = intake.mime;
  const size = intake.kind === "image" ? readImageSize(await header(file), intake.mime) : null;
  const name = cleanName(
    intake.kind === "image" ? imageOnlyName(file.name, intake.mime, now) : file.name,
    "file",
  );
  const base = { attachment_id: id, name, mime, size: file.size };

  if (size !== null && tooManyPixels(size)) {
    return { ok: false, reason: TOO_BIG };
  }

  if (shrink && size !== null) {
    return asJpeg(await shrinkImage(file, INLINE_IMAGE_BYTES), file, id, staged, "image.jpg");
  }

  /* unreadable header: send the bytes as a file */
  if (size === null) {
    const asFile = checkLimits({ kind: "file", size: file.size }, staged);

    if (!asFile.ok) {
      return asFile;
    }

    return { ok: true, prepared: { body: { ...base, kind: "file" }, blob: file, preview: null } };
  }

  return { ok: true, prepared: await asImage(file, base, size) };
}
