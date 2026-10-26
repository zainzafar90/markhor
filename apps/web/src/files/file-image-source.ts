export type ImageSource = {
  url: string;
  release(): void;
};

const SVG_TYPE = "image/svg+xml";
const CHUNK = 0x8000;

async function dataUrl(blob: Blob): Promise<string> {
  const bytes = new Uint8Array(await blob.arrayBuffer());
  let text = "";

  for (let at = 0; at < bytes.length; at += CHUNK) {
    text += String.fromCharCode(...bytes.subarray(at, at + CHUNK));
  }

  return `data:${blob.type};base64,${btoa(text)}`;
}

/* a blob url keeps this origin, so an svg there could run as a page */
export async function imageSource(
  blob: Blob,
  makeObjectUrl: (blob: Blob) => string,
  revokeObjectUrl: (url: string) => void,
): Promise<ImageSource> {
  if (blob.type === SVG_TYPE) {
    return { url: await dataUrl(blob), release: () => {} };
  }

  const url = makeObjectUrl(blob);

  return { url, release: () => revokeObjectUrl(url) };
}
