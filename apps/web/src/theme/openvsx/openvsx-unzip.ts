import { OpenVsxError } from "./openvsx-error.ts";
import {
  MAX_ENTRIES,
  MAX_JSON_ENTRY_BYTES,
  MAX_UNPACKED_BYTES,
  MAX_VSIX_BYTES,
} from "./openvsx-limits.ts";
import { assertSafeEntry } from "./openvsx-zip-path.ts";

const JSON_ENTRY = /^extension\/.+\.jsonc?$/i;

type Entry = { name: string; size: number; originalSize: number; compression: number };

function wanted(): (entry: Entry) => boolean {
  let count = 0;
  let unpacked = 0;

  return (entry) => {
    count += 1;
    unpacked += entry.originalSize;

    if (count > MAX_ENTRIES || unpacked > MAX_UNPACKED_BYTES) {
      throw new OpenVsxError("That theme package unpacks to more than is safe.");
    }

    assertSafeEntry(entry.name);

    if (entry.compression === 0 && entry.size !== entry.originalSize) {
      throw new OpenVsxError("That theme package has inconsistent file sizes.");
    }

    if (!JSON_ENTRY.test(entry.name)) {
      return false;
    }

    if (entry.originalSize > MAX_JSON_ENTRY_BYTES) {
      throw new OpenVsxError("A file in that theme package is too large.");
    }

    return true;
  };
}

function assertRealSizes(files: Record<string, Uint8Array>): void {
  let total = 0;

  for (const data of Object.values(files)) {
    total += data.length;

    if (data.length > MAX_JSON_ENTRY_BYTES || total > MAX_UNPACKED_BYTES) {
      throw new OpenVsxError("A file in that theme package is too large.");
    }
  }
}

export async function unzipJsonFiles(bytes: Uint8Array): Promise<Map<string, string>> {
  if (bytes.byteLength > MAX_VSIX_BYTES) {
    throw new OpenVsxError("That theme package is too large.");
  }

  const { unzipSync, strFromU8 } = await import("fflate");
  const keep = wanted();

  try {
    const files = unzipSync(bytes, { filter: keep });

    assertRealSizes(files);

    return new Map(Object.entries(files).map(([name, data]) => [name, strFromU8(data)]));
  } catch (error) {
    if (error instanceof OpenVsxError) {
      throw error;
    }

    throw new OpenVsxError("That theme package could not be opened.");
  }
}
