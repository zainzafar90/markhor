import { AGENT_SUPPORT } from "../../controls/agent-controls.ts";
import type { Harness } from "../../contract/agent/harness-contract.ts";
import { openModelPicker } from "../../models/model-picker.tsx";
import type { ChatWorkspace } from "../../shell/chat-workspace.ts";
import { markhorRunner } from "../slash/markhor-command.ts";
import type { ComposerText } from "../use-composer-text.ts";
import { useComposerMenu, type ComposerMenu } from "./use-composer-menu.ts";

type Wiring = {
  draft: ComposerText;
  conversationId: string;
  workspace: ChatWorkspace;
  harness: Harness | null;
  offline: boolean;
  showStash(): void;
  plan: Parameters<typeof markhorRunner>[0]["plan"];
};

export function useChatMenu(wiring: Wiring): ComposerMenu {
  const summary = wiring.workspace.summary;

  return useComposerMenu({
    draft: wiring.draft,
    conversationId: wiring.conversationId,
    folder: `${summary?.project_id}:${summary?.worktree_id}`,
    projectId: summary?.project_id ?? null,
    offline: wiring.offline,
    runMarkhor: markhorRunner({
      openModel: openModelPicker,
      showStash: wiring.showStash,
      plan: wiring.plan,
    }),
    planSupported: wiring.harness !== null && AGENT_SUPPORT[wiring.harness].plan,
  });
}
