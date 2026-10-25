export const IMAGE_MIMES = ["image/png", "image/jpeg", "image/gif", "image/webp"] as const;

export type ImageMime = (typeof IMAGE_MIMES)[number];

export type FileIntake =
  | { kind: "image"; mime: ImageMime }
  | { kind: "heic" }
  | { kind: "file"; mime: string };

const BY_EXTENSION: Record<string, ImageMime> = {
  png: "image/png",
  jpg: "image/jpeg",
  jpeg: "image/jpeg",
  gif: "image/gif",
  webp: "image/webp",
};

const EXTENSION: Record<ImageMime, string> = {
  "image/png": "png",
  "image/jpeg": "jpg",
  "image/gif": "gif",
  "image/webp": "webp",
};

const HEIC_TYPE = /^image\/hei[cf]$/i;

const HEIC_EXTENSION = /\.hei[cf]$/i;

function extensionOf(name: string): string {
  const dot = name.lastIndexOf(".");

  return dot < 0 ? "" : name.slice(dot + 1).toLowerCase();
}

function untyped(type: string): boolean {
  return type === "" || type.toLowerCase() === "application/octet-stream";
}

/* Finder drags often omit the type */
export function classifyFile(file: { name: string; type: string }): FileIntake {
  if (HEIC_TYPE.test(file.type) || (untyped(file.type) && HEIC_EXTENSION.test(file.name))) {
    return { kind: "heic" };
  }

  const typed = IMAGE_MIMES.find((mime) => mime === file.type.toLowerCase());

  if (typed !== undefined) {
    return { kind: "image", mime: typed };
  }

  const guessed = untyped(file.type) ? BY_EXTENSION[extensionOf(file.name)] : undefined;

  if (guessed !== undefined) {
    return { kind: "image", mime: guessed };
  }

  return { kind: "file", mime: untyped(file.type) ? "application/octet-stream" : file.type };
}

/* iOS pastes images with no name */
export function imageOnlyName(name: string, mime: ImageMime, now: number): string {
  return name.trim() === "" ? `image-${now}.${EXTENSION[mime]}` : name;
}

export function jpegName(name: string): string {
  const dot = name.lastIndexOf(".");

  return `${dot > 0 ? name.slice(0, dot) : name || "photo"}.jpg`;
}
