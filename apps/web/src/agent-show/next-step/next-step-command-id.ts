import { sha256 } from "../../retry-edit/resend-sha256.ts";

const NAMESPACE = "markhor-next-step-reply";
const UUID_BYTES = 16;

function format(bytes: Uint8Array): string {
  const hex = Array.from(bytes, (byte) => byte.toString(16).padStart(2, "0")).join("");

  return `${hex.slice(0, 8)}-${hex.slice(8, 12)}-${hex.slice(12, 16)}-${hex.slice(16, 20)}-${hex.slice(20)}`;
}

/* sync: the tap disables before any await */
export function replyCommandId(blockId: string, index: number): string {
  const input = new TextEncoder().encode(`${NAMESPACE}\0${index}\0${blockId}`);
  const bytes = sha256(input).slice(0, UUID_BYTES);

  bytes[6] = ((bytes[6] ?? 0) & 0x0f) | 0x80;
  bytes[8] = ((bytes[8] ?? 0) & 0x3f) | 0x80;

  return format(bytes);
}
