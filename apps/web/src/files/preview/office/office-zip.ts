import { Unzip, UnzipInflate, UnzipPassThrough, type UnzipFile } from "fflate";

export const OFFICE_LIMITS = {
  fileBytes: 20 * 1024 * 1024,
  entries: 4000,
  entryBytes: 8 * 1024 * 1024,
  unpackedBytes: 24 * 1024 * 1024,
} as const;

export class OfficeError extends Error {}

/* backslash, drive, absolute and dot-dot names are refused */
export function safeEntryName(name: string): boolean {
  return (
    name.length > 0 &&
    name.length <= 260 &&
    !name.startsWith("/") &&
    !name.includes("\\") &&
    !name.includes("\0") &&
    !/^[a-zA-Z]:/.test(name) &&
    !name.split("/").includes("..")
  );
}

type Limits = { [K in keyof typeof OFFICE_LIMITS]: number };

type Collect = {
  limits: Limits;
  state: { total: number };
  sink: Map<string, Uint8Array>;
  failure: (error: OfficeError) => void;
};

function collect(file: UnzipFile, into: Collect): void {
  const { limits, state, sink, failure } = into;
  const parts: Uint8Array[] = [];
  let size = 0;

  file.ondata = (error, chunk, final) => {
    if (error) {
      failure(new OfficeError("The zip data is damaged."));
      file.terminate();

      return;
    }

    size += chunk.length;
    state.total += chunk.length;

    if (size > limits.entryBytes || state.total > limits.unpackedBytes) {
      failure(new OfficeError("The file unpacks to more than the preview limit."));
      file.terminate();

      return;
    }

    parts.push(chunk);

    if (final) {
      sink.set(file.name, concat(parts, size));
    }
  };
  file.start();
}

function concat(parts: Uint8Array[], size: number): Uint8Array {
  const out = new Uint8Array(size);
  let at = 0;

  for (const part of parts) {
    out.set(part, at);
    at += part.length;
  }

  return out;
}

/* only wanted entries inflate */
export function unzipWanted(
  bytes: Uint8Array,
  wanted: (name: string) => boolean,
  limits: Limits = OFFICE_LIMITS,
): Map<string, Uint8Array> {
  if (bytes.length > limits.fileBytes) {
    throw new OfficeError("The file is larger than the preview limit.");
  }

  const found = new Map<string, Uint8Array>();
  const state = { total: 0 };
  let failure: OfficeError | null = null;
  let entries = 0;
  const unzip = new Unzip((file) => {
    entries += 1;

    if (entries > limits.entries) {
      failure ??= new OfficeError("The zip has too many entries.");

      return;
    }

    if (!safeEntryName(file.name)) {
      failure ??= new OfficeError("The zip has an unsafe entry name.");

      return;
    }

    if (wanted(file.name) && !file.name.endsWith("/")) {
      collect(file, { limits, state, sink: found, failure: (error) => (failure ??= error) });
    }
  });

  unzip.register(UnzipInflate);
  unzip.register(UnzipPassThrough);

  try {
    unzip.push(bytes, true);
  } catch {
    throw new OfficeError("This is not a readable zip file.");
  }

  if (failure !== null) {
    throw failure;
  }

  return found;
}
