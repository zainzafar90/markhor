import { planToggleValue } from "../../controls/agent-controls.ts";
import type { ChatSetting } from "../../models/use-chat-setting.ts";
import type { MarkhorCommandId } from "./slash-items.ts";

type Deps = {
  openModel(): void;
  showStash(): void;
  plan: Pick<ChatSetting, "shown" | "choose">;
};

export function markhorRunner(deps: Deps): (id: MarkhorCommandId) => void {
  return (id) => {
    switch (id) {
      case "model": {
        deps.openModel();

        return;
      }
      case "stash": {
        deps.showStash();

        return;
      }
      case "plan": {
        deps.plan.choose(planToggleValue(deps.plan.shown));

        return;
      }
    }
  };
}
