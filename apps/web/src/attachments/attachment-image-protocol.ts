export type ImageJob = { id: number; blob: Blob; heic: boolean };

export type ImageResult =
  | {
      id: number;
      ok: true;
      width: number;
      height: number;
      /* HEIC only: the JPEG to upload */
      converted: Blob | null;
      thumbnail: Blob | null;
    }
  | { id: number; ok: false; reason: string };
