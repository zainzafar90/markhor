const FNV_OFFSET = 0x811c9dc5;
const FNV_PRIME = 0x01000193;
const SALTS = [0, 1, 2, 3];

function fnv(text: string): number {
  let hash = FNV_OFFSET;

  for (let at = 0; at < text.length; at += 1) {
    hash = Math.imul(hash ^ text.charCodeAt(at), FNV_PRIME) >>> 0;
  }

  return hash;
}

function hex32(value: number): string {
  return value.toString(16).padStart(8, "0");
}

/* same block and button always give the same id */
export function replyCommandId(blockId: string, index: number): string {
  const text = SALTS.map((salt) => hex32(fnv(`${blockId}:${index}:${salt}`))).join("");
  const variant = 8 + (Number.parseInt(text.charAt(16), 16) % 4);

  return [
    text.slice(0, 8),
    text.slice(8, 12),
    `7${text.slice(13, 16)}`,
    `${variant.toString(16)}${text.slice(17, 20)}`,
    text.slice(20, 32),
  ].join("-");
}
