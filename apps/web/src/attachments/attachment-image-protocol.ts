/* maxBytes set: shrink to a JPEG under it */
export type ImageJob = { id: number; blob: Blob; heic: boolean; maxBytes: number | null };

export type ImageResult =
  | {
      id: number;
      ok: true;
      width: number;
      height: number;
      /* HEIC or shrink only: the JPEG to upload */
      converted: Blob | null;
      thumbnail: Blob | null;
    }
  | { id: number; ok: false; reason: string };
