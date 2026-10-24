import { COMMAND_KINDS, type CommandKind } from "./command-contract.ts";
import { readExact, readNullableUuid, readUuid } from "./contract-reader.ts";

export type FingerprintInput = {
  conversation_id: string;
  kind: CommandKind;
  text: string;
  model: string | null;
  expected_run_id: string | null;
};

export type FingerprintVector = FingerprintInput & { fingerprint: string };

function toHex(bytes: ArrayBuffer): string {
  return Array.from(new Uint8Array(bytes), (byte) => byte.toString(16).padStart(2, "0")).join("");
}

/* JSON.stringify matches serde_json compact output */
export async function commandFingerprint(input: FingerprintInput): Promise<string> {
  const canonical = JSON.stringify([
    "zenro.cmd.v1",
    input.conversation_id,
    input.kind,
    input.text,
    input.model,
    input.expected_run_id,
  ]);

  const digest = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(canonical));

  return toHex(digest);
}

export function readFingerprintVector(value: unknown): FingerprintVector {
  const vector = readExact(value, "vector", [
    "conversation_id",
    "kind",
    "text",
    "model",
    "expected_run_id",
    "fingerprint",
  ]);

  return {
    conversation_id: readUuid(vector, "conversation_id"),
    kind: vector.oneOf("kind", COMMAND_KINDS),
    text: vector.str("text"),
    model: vector.nullableStr("model"),
    expected_run_id: readNullableUuid(vector, "expected_run_id"),
    fingerprint: vector.str("fingerprint"),
  };
}
