export type MediaKind = "audio" | "video";

const AUDIO = new Set(["mp3", "m4a", "aac", "wav", "flac", "ogg", "oga", "opus"]);

const VIDEO = new Set(["mp4", "m4v", "webm", "mov"]);

/* by extension, as the server's media route does */
export function mediaKind(path: string): MediaKind | null {
  const dot = path.lastIndexOf(".");
  const extension = dot < 0 ? "" : path.slice(dot + 1).toLowerCase();

  if (AUDIO.has(extension)) {
    return "audio";
  }

  return VIDEO.has(extension) ? "video" : null;
}

export function mediaName(path: string): string {
  return path.slice(path.lastIndexOf("/") + 1);
}
