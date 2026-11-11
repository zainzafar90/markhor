import type { Harness } from "../../contract/agent/harness-contract.ts";
import { sendKeySetting } from "../../feel/feel-send-key.ts";
import { HARNESS_LABEL } from "../../harness/harness-choice.ts";
import { currentShortcutEnv } from "../../shortcuts/use-shortcut-bindings.ts";
import { useDrawerScope } from "../../shell/use-shell-width.ts";
import { composerPlaceholder, newLineHint } from "../composer-placeholder.ts";

export function useComposerPlaceholder(state: {
  declining: boolean;
  running: boolean;
  harness: Harness | null;
}): string {
  const agent = state.harness ? HARNESS_LABEL[state.harness] : "the agent";

  return composerPlaceholder({ declining: state.declining, running: state.running, agent });
}

/* null on touch: no hardware keyboard */
export function useNewLineHint(): string | null {
  const sendKey = sendKeySetting.use();
  const touch = useDrawerScope() !== null;

  return touch ? null : newLineHint(sendKey, currentShortcutEnv().platform);
}
