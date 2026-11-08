import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { moveSendRefusal } from "../transfer/transfer-chat-state.ts";
import { settledChip, useSwitchDivider } from "./handoff-chip-settled.ts";
import { chipRefusal } from "./handoff-chip-view.ts";
import { useAgentSwitch, type AgentSwitch } from "./use-agent-switch.ts";
import { useHandoffChip, type HandoffChipState } from "./use-handoff-chip.ts";

export type ComposerHandoff = {
  agent: AgentSwitch;
  chip: HandoffChipState;
  refusal: string | null;
};

export function useComposerHandoff(
  store: TranscriptStore,
  summary: ConversationSummary | null,
): ComposerHandoff {
  const agent = useAgentSwitch(store, summary);
  const chip = useHandoffChip(store.conversationId, summary);
  const dividerShown = useSwitchDivider(store, summary);

  return {
    agent,
    chip: { ...chip, view: settledChip(chip.view, dividerShown) },
    refusal: chipRefusal(chip.view) ?? moveSendRefusal(summary),
  };
}
