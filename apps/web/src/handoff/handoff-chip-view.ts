import type { AccountView } from "../contract/agent/account-contract.ts";
import type { AcpAgent } from "../contract/agent/acp-agent-contract.ts";
import type { AgentRef, PendingSwitch } from "../contract/transfer/handoff-contract.ts";
import type { HandoffPreview } from "../contract/transfer/handoff-preview-contract.ts";
import { accountName } from "./handoff-agent-label.ts";
import { formatTokens } from "./handoff-format.ts";

export type ChipView =
  | { kind: "loading"; label: string }
  | { kind: "failed"; label: string; message: string }
  | { kind: "refused"; label: string; refusal: string }
  | { kind: "empty"; label: string }
  | { kind: "brief"; label: string; text: string; omitted: number };

export type ChipPreview =
  | { kind: "loading" }
  | { kind: "failed"; message: string }
  | { kind: "ready"; preview: HandoffPreview };

function lead(pending: PendingSwitch): string {
  switch (pending.kind) {
    case "switched": {
      return pending.resumes ? "Switching back to" : "Switching to";
    }
    case "fresh": {
      return "Fresh session on";
    }
    case "started_fresh": {
      return "Starting fresh on";
    }
    case "moved": {
      return `Moved from ${pending.moved_from ?? "another machine"}, continuing on`;
    }
  }
}

function readyView(head: string, preview: HandoffPreview): ChipView {
  if (preview.refusal !== null) {
    return { kind: "refused", label: `${head} · can't hand over`, refusal: preview.refusal };
  }

  if (preview.brief === null) {
    return { kind: "empty", label: `${head} · no brief needed` };
  }

  return {
    kind: "brief",
    label: `${head} · brief ${formatTokens(preview.brief.tokens)} tokens`,
    text: preview.brief.text,
    omitted: preview.brief.omitted_turns,
  };
}

export function chipView(input: {
  target: AgentRef;
  pending: PendingSwitch;
  preview: ChipPreview;
  acpAgents: readonly AcpAgent[];
  accounts?: readonly AccountView[];
}): ChipView {
  const name = accountName(input.target, input.acpAgents, input.accounts ?? []);
  const head = `${lead(input.pending)} ${name}`;
  const { preview } = input;

  switch (preview.kind) {
    case "loading": {
      return { kind: "loading", label: `${head} · reading the brief…` };
    }
    case "failed": {
      return { kind: "failed", label: `${head} · brief unavailable`, message: preview.message };
    }
    case "ready": {
      return readyView(head, preview.preview);
    }
  }
}

export function chipRefusal(view: ChipView | null): string | null {
  return view?.kind === "refused" ? view.refusal : null;
}
