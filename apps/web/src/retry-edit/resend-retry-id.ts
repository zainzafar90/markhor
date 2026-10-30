const DOMAIN = new TextEncoder().encode("markhor-retry-failed");
const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;
const UUID_BYTES = 16;

function bytesOf(id: string): Uint8Array {
  if (!UUID.test(id)) {
    throw new Error("retry id needs a uuid");
  }

  const hex = id.replaceAll("-", "");

  return Uint8Array.from({ length: UUID_BYTES }, (_, index) =>
    Number.parseInt(hex.slice(index * 2, index * 2 + 2), 16),
  );
}

function format(bytes: Uint8Array): string {
  const hex = Array.from(bytes, (byte) => byte.toString(16).padStart(2, "0")).join("");

  return `${hex.slice(0, 8)}-${hex.slice(8, 12)}-${hex.slice(12, 16)}-${hex.slice(16, 20)}-${hex.slice(20)}`;
}

/* same digest as the server's send-again of a failed run */
export async function retryFailedId(original: string): Promise<string> {
  const input = new Uint8Array(DOMAIN.length + UUID_BYTES);

  input.set(DOMAIN);
  input.set(bytesOf(original), DOMAIN.length);

  const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", input)).slice(0, UUID_BYTES);

  digest[6] = ((digest[6] ?? 0) & 0x0f) | 0x80;
  digest[8] = ((digest[8] ?? 0) & 0x3f) | 0x80;

  return format(digest);
}
