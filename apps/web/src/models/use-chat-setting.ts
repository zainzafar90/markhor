import { useQueryClient } from "@tanstack/react-query";
import { useSyncExternalStore } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { PERMISSION_MODES, PLAN_MODES } from "../contract/agent/agent-controls-contract.ts";
import type { ChatSettings } from "../contract/conversation/chat-settings-contract.ts";
import { OPTION_FIELDS, optionChange } from "../controls/agent-options.ts";
import { conversationsKey } from "../environments/env-query-keys.ts";
import { shownModel, type ModelChange } from "./model-change.ts";
import type { SettingField } from "./model-saver-list.ts";
import { chatModelSaver } from "./model-saver-owner.ts";

export type ChatSetting = {
  shown: string;
  change: ModelChange;
  choose(value: string): void;
};

/* unknown mode or plan sends nothing; server rejects */
function settingsBody(field: SettingField, value: string, expected: number): ChatSettings {
  return {
    subagents: null,
    default_model: field === "default_model" ? value : null,
    permission_mode:
      field === "permission_mode"
        ? (PERMISSION_MODES.find((mode) => mode === value) ?? null)
        : null,
    plan: field === "plan" ? (PLAN_MODES.find((plan) => plan === value) ?? null) : null,
    effort: field === "effort" ? value : null,
    expected_settings_revision: expected,
  };
}

/* saved: the list's value, null until loaded */
export function useChatSetting(
  conversationId: string,
  field: SettingField,
  saved: string | null,
  fallback: string,
): ChatSetting {
  const session = useAppSession();
  const client = useQueryClient();
  const envKey = session.environment.key;
  const saver = chatModelSaver(envKey, {
    client,
    listKey: conversationsKey(envKey),
    conversationId,
    field,
    save(value, expected) {
      const option = OPTION_FIELDS.find((each) => each === field);

      return option === undefined
        ? session.api.changeSettings(conversationId, settingsBody(field, value, expected))
        : session.api.changeAgentOptions(conversationId, optionChange(option, value, expected));
    },
    onFailure(result) {
      if (result.kind === "rejected" && result.status === 401) {
        session.reportUnauthorized();
      }

      console.error("markhor: chat setting change failed", {
        conversationId,
        field,
        kind: result.kind,
      });
    },
  });
  const change = useSyncExternalStore(saver.subscribe, saver.change);

  return {
    shown: shownModel(saved ?? fallback, change),
    change,
    choose: (value) => saver.choose(value),
  };
}
