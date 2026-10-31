import { COMMAND_KINDS, type CommandKind } from "./command-contract.ts";
import { readOptionalFlag, readOptionalIds } from "../workspace/attachment-contract.ts";
import { readExact, readNullableUuid, readUuid } from "../contract-reader.ts";

export type FingerprintInput = {
  conversation_id: string;
  kind: CommandKind;
  text: string;
  model: string | null;
  expected_run_id: string | null;
  attachments?: readonly string[];
  images_as_files?: boolean;
};

export type FingerprintVector = FingerprintInput & { fingerprint: string };

function toHex(bytes: ArrayBuffer): string {
  return Array.from(new Uint8Array(bytes), (byte) => byte.toString(16).padStart(2, "0")).join("");
}

/* JSON.stringify matches serde_json compact output */
export async function commandFingerprint(input: FingerprintInput): Promise<string> {
  const attachments = input.attachments ?? [];
  const imagesAsFiles = input.images_as_files ?? false;
  const parts: unknown[] = [
    "markhor.cmd.v1",
    input.conversation_id,
    input.kind,
    input.text,
    input.model,
    input.expected_run_id,
  ];

  /* text-only commands keep their v1 fingerprint */
  if (attachments.length > 0 || imagesAsFiles) {
    parts.push(attachments, imagesAsFiles);
  }

  const canonical = JSON.stringify(parts);

  const digest = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(canonical));

  return toHex(digest);
}

export function readFingerprintVector(value: unknown): FingerprintVector {
  const vector = readExact(
    value,
    "vector",
    ["conversation_id", "kind", "text", "model", "expected_run_id", "fingerprint"],
    ["attachments", "images_as_files"],
  );

  return {
    attachments: readOptionalIds(vector, "attachments"),
    images_as_files: readOptionalFlag(vector, "images_as_files"),
    conversation_id: readUuid(vector, "conversation_id"),
    kind: vector.oneOf("kind", COMMAND_KINDS),
    text: vector.str("text"),
    model: vector.nullableStr("model"),
    expected_run_id: readNullableUuid(vector, "expected_run_id"),
    fingerprint: vector.str("fingerprint"),
  };
}
