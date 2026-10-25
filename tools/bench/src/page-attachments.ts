/* random pixels drawn up from noise width; smaller is smoother */
export type FileSpec =
  | { kind: "png" | "jpeg"; name: string; width: number; height: number; noiseWidth: number }
  | { kind: "bytes"; name: string; size: number };

export type Milestone = "tile" | "thumbnail" | "ready";

/* performance.now stamps at paint; null: never reached */
export type AddTimes = {
  fileBytes: number;
  dispatchedAt: number;
  tileAt: number;
  thumbnailAt: number | null;
  readyAt: number;
};

/* in page: build the file, add it, stamp painted milestones */
export async function addFileInPage(spec: FileSpec): Promise<AddTimes> {
  /* getRandomValues takes at most 64 KiB */
  const chunk = 65_536;
  const tileSelector = '[data-testid="attachment-tile"]';
  const fill = (bytes: Uint8Array<ArrayBuffer>): void => {
    for (let offset = 0; offset < bytes.length; offset += chunk) {
      crypto.getRandomValues(bytes.subarray(offset, offset + chunk));
    }
  };
  const image = async (picture: Extract<FileSpec, { kind: "png" | "jpeg" }>): Promise<Blob> => {
    const noise = new OffscreenCanvas(
      picture.noiseWidth,
      Math.round((picture.noiseWidth * picture.height) / picture.width),
    );
    const canvas = new OffscreenCanvas(picture.width, picture.height);
    const noiseContext = noise.getContext("2d");
    const context = canvas.getContext("2d");

    if (!noiseContext || !context) {
      throw new Error("no 2d context");
    }

    const pixels = noiseContext.createImageData(noise.width, noise.height);

    fill(new Uint8Array(pixels.data.buffer));

    for (let index = 3; index < pixels.data.length; index += 4) {
      pixels.data[index] = 255;
    }

    noiseContext.putImageData(pixels, 0, 0);
    context.drawImage(noise, 0, 0, picture.width, picture.height);

    return canvas.convertToBlob({ type: `image/${picture.kind}`, quality: 0.9 });
  };
  const random = (size: number): Blob => {
    const bytes = new Uint8Array(size);

    fill(bytes);
    return new Blob([bytes]);
  };
  const blob = spec.kind === "bytes" ? random(spec.size) : await image(spec);
  const type = spec.kind === "bytes" ? "application/octet-stream" : blob.type;
  const file = new File([blob], spec.name, { type });
  const input = document.querySelector<HTMLInputElement>('[data-testid="attachment-input"]');

  if (!input) {
    throw new Error("no attachment input");
  }

  if (document.querySelector(tileSelector)) {
    throw new Error("a tile is still staged");
  }

  const transfer = new DataTransfer();

  transfer.items.add(file);
  input.files = transfer.files;

  const tile = (): HTMLElement | null => document.querySelector<HTMLElement>(tileSelector);
  const reached: Record<Milestone, () => boolean> = {
    tile: () => tile() !== null,
    thumbnail: () => (tile()?.querySelector(".attachment-tile-image") ?? null) !== null,
    ready: () => tile()?.dataset["state"] === "ready",
  };
  const stamps = new Map<Milestone, Promise<number>>();
  const stamp = (milestone: Milestone): void => {
    const painted = new Promise<number>((resolve) => {
      requestAnimationFrame(() => {
        const channel = new MessageChannel();

        channel.port1.addEventListener("message", () => resolve(performance.now()));
        channel.port1.start();
        channel.port2.postMessage(null);
      });
    });

    stamps.set(milestone, painted);
  };

  const done = new Promise<void>((resolve, reject) => {
    const timer = setTimeout(() => {
      observer.disconnect();
      reject(new Error(`${spec.name}: stuck at ${tile()?.dataset["state"] ?? "no tile"}`));
    }, 30_000);
    const check = (): void => {
      for (const milestone of ["tile", "thumbnail", "ready"] as const) {
        if (!stamps.has(milestone) && reached[milestone]()) {
          stamp(milestone);
        }
      }

      const state = tile()?.dataset["state"] ?? "";

      if (["refused", "failed", "lost"].includes(state) || stamps.has("ready")) {
        clearTimeout(timer);
        observer.disconnect();

        if (stamps.has("ready")) {
          resolve();
          return;
        }

        reject(new Error(`${spec.name}: tile ${state}: ${tile()?.textContent ?? ""}`));
      }
    };
    const observer = new MutationObserver(check);

    observer.observe(document.body, { subtree: true, childList: true, attributes: true });
  });
  const dispatchedAt = performance.now();

  input.dispatchEvent(new Event("change", { bubbles: true }));
  await done;

  return {
    fileBytes: file.size,
    dispatchedAt,
    tileAt: (await stamps.get("tile")) ?? Number.NaN,
    thumbnailAt: (await stamps.get("thumbnail")) ?? null,
    readyAt: (await stamps.get("ready")) ?? Number.NaN,
  };
}
