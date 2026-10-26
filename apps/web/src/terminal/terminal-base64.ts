const SLICE = 0x8000;

export function encodeBytes(bytes: Uint8Array): string {
  let binary = "";

  for (let at = 0; at < bytes.length; at += SLICE) {
    binary += String.fromCharCode(...bytes.subarray(at, at + SLICE));
  }

  return btoa(binary);
}

export function encodeText(text: string): string {
  return encodeBytes(new TextEncoder().encode(text));
}

/* throws on bad input: corrupt output must not reach the screen */
export function decodeBase64(text: string): Uint8Array {
  const binary = atob(text);
  const bytes = new Uint8Array(binary.length);

  for (let at = 0; at < binary.length; at += 1) {
    bytes[at] = binary.charCodeAt(at);
  }

  return bytes;
}
