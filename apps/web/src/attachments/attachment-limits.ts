import {
  MAX_FILE_BYTES,
  MAX_FILES_PER_MESSAGE,
  MAX_IMAGE_BYTES,
  MAX_MESSAGE_BYTES,
  type AttachmentKind,
} from "../contract/workspace/attachment-contract.ts";

/* ported from T3 Code (MIT): apps/web/src/lib/imageCompression.ts */
const SHRINK_MAX_EDGE = 2000;
const QUALITY_STEPS = [0.92, 0.85, 0.78, 0.68] as const;
const SCALE_STEPS = [1, 0.75, 0.55] as const;

/* claude refuses larger inline images */
export const INLINE_IMAGE_BYTES = 5 * 1024 * 1024;

/* bounds the decode memory of a shrink */
export const MAX_SHRINK_SOURCE_BYTES = 50 * 1024 * 1024;

export type Shrunk = { blob: Blob; size: { width: number; height: number } };

type LimitCheck = { ok: true } | { ok: false; reason: string };

const UNITS = ["B", "KB", "MB", "GB"] as const;

export function formatBytes(bytes: number): string {
  let value = bytes;
  let unit = 0;

  while (value >= 1024 && unit < UNITS.length - 1) {
    value /= 1024;
    unit += 1;
  }

  const shown = unit === 0 || value >= 10 ? Math.round(value) : Math.round(value * 10) / 10;

  return `${shown} ${UNITS[unit]}`;
}

/* the server checks the same limits again */
export function checkLimits(
  next: { kind: AttachmentKind; size: number },
  staged: readonly { size: number }[],
): LimitCheck {
  if (next.size === 0) {
    return { ok: false, reason: "The file is empty." };
  }

  if (staged.length >= MAX_FILES_PER_MESSAGE) {
    return { ok: false, reason: `A message holds at most ${MAX_FILES_PER_MESSAGE} files.` };
  }

  const limit = next.kind === "image" ? MAX_IMAGE_BYTES : MAX_FILE_BYTES;

  if (next.size > limit) {
    const what = next.kind === "image" ? "Images" : "Files";

    return {
      ok: false,
      reason: `${what} can be up to ${formatBytes(limit)}; this is ${formatBytes(next.size)}.`,
    };
  }

  const total = staged.reduce((sum, item) => sum + item.size, next.size);

  if (total > MAX_MESSAGE_BYTES) {
    return {
      ok: false,
      reason: `All files in a message can be up to ${formatBytes(MAX_MESSAGE_BYTES)}.`,
    };
  }

  return { ok: true };
}

/* never enlarges; null: nothing fit */
export async function shrinkUnder(
  size: { width: number; height: number },
  maxBytes: number,
  encode: (size: { width: number; height: number }, quality: number) => Promise<Blob>,
): Promise<Shrunk | null> {
  const edge = Math.max(size.width, size.height);
  const base = Math.min(SHRINK_MAX_EDGE, edge);

  for (const step of SCALE_STEPS) {
    const scale = (base * step) / edge;
    const fitted = {
      width: Math.max(1, Math.round(size.width * scale)),
      height: Math.max(1, Math.round(size.height * scale)),
    };

    for (const quality of QUALITY_STEPS) {
      const blob = await encode(fitted, quality);

      if (blob.size <= maxBytes) {
        return { blob, size: fitted };
      }
    }
  }

  return null;
}
