import { withoutSecrets } from "../../errors/error-secrets.ts";

type ToolText = { input_preview: string; output_preview: string | null };

export type MaskedToolBody = { input: string; output: string | null };

export function maskToolBody(tool: ToolText): MaskedToolBody {
  return {
    input: withoutSecrets(tool.input_preview),
    output: tool.output_preview === null ? null : withoutSecrets(tool.output_preview),
  };
}
