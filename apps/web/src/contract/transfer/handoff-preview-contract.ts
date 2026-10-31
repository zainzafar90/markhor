import { readExact, readUuid } from "../contract-reader.ts";
import { readPendingSwitch, type PendingSwitch } from "./handoff-contract.ts";

export type BriefView = {
  text: string;
  tokens: number;
  budget_tokens: number;
  omitted_turns: number;
};

export type HandoffPreview = {
  environment_id: string;
  pending: PendingSwitch | null;
  brief: BriefView | null;
  refusal: string | null;
};

function readBrief(value: unknown, path: string): BriefView {
  const brief = readExact(value, path, ["text", "tokens", "budget_tokens", "omitted_turns"]);

  return {
    text: brief.str("text"),
    tokens: brief.uint("tokens"),
    budget_tokens: brief.uint("budget_tokens"),
    omitted_turns: brief.uint("omitted_turns"),
  };
}

export function readHandoffPreview(value: unknown): HandoffPreview {
  const preview = readExact(value, "handoff_preview", [
    "environment_id",
    "pending",
    "brief",
    "refusal",
  ]);
  const pending = preview.raw("pending");
  const brief = preview.raw("brief");

  return {
    environment_id: readUuid(preview, "environment_id"),
    pending: pending === null ? null : readPendingSwitch(pending, "handoff_preview.pending"),
    brief: brief === null ? null : readBrief(brief, "handoff_preview.brief"),
    refusal: preview.nullableStr("refusal"),
  };
}
