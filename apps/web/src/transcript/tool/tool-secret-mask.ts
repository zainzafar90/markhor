import { isCredential } from "../../errors/error-secrets-keys.ts";
import { HIDDEN } from "../../errors/error-secrets-runs.ts";
import { isRecord } from "../../contract/contract-reader.ts";
import { withoutSecrets } from "../../errors/error-secrets.ts";

type ToolText = { input_preview: string; output_preview: string | null };

export type MaskedToolBody = { input: string; output: string | null };

export function maskToolBody(tool: ToolText): MaskedToolBody {
  return {
    input: withoutSecrets(tool.input_preview),
    output: tool.output_preview === null ? null : withoutSecrets(tool.output_preview),
  };
}

function maskValue(value: unknown): unknown {
  if (Array.isArray(value)) {
    return value.map(maskValue);
  }

  return isRecord(value) ? maskedArgs(value) : value;
}

/* credential keys hide values at any depth */
export function maskedArgs(args: Record<string, unknown>): Record<string, unknown> {
  return Object.fromEntries(
    Object.entries(args).map(([key, value]) => [
      key,
      isCredential(key) ? HIDDEN : maskValue(value),
    ]),
  );
}
