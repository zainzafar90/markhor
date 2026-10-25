import { useEffect } from "react";

import { openChatId, selectConversation } from "../conversations/use-selected-conversation.ts";
import { deviceStorage } from "../markdown/code-run-setting.ts";
import { createPushApi, type PushApi } from "./push-api.ts";
import { turnPushOn } from "./push-device.ts";
import { BEAT_MS, beatDue, openChatRequest, type LastBeat } from "./push-presence.ts";
import { readPushRecord, savePushRecord } from "./push-record.ts";
import { browserPushSupport } from "./push-support.ts";

/* heals a lost or re-keyed subscription without prompting */
async function resync(api: PushApi): Promise<void> {
  if (readPushRecord(deviceStorage()) === null) {
    return;
  }

  const outcome = await turnPushOn(api, false);

  if (outcome.kind === "on") {
    savePushRecord(deviceStorage(), outcome.subscriptionId);
  } else if (outcome.kind === "failed") {
    console.warn("zenro: phone notifications not refreshed", outcome.message);
  } else {
    savePushRecord(deviceStorage(), null);
  }
}

function onScreenChat(): string | null {
  return document.visibilityState === "visible" ? openChatId() : null;
}

/* keeps this device's push subscription and presence current */
export function usePushDevice(enabled: boolean): void {
  useEffect(() => {
    if (!enabled || browserPushSupport() !== "ready") {
      return;
    }

    const api = createPushApi();
    let last: LastBeat = null;

    function beat(): void {
      const id = readPushRecord(deviceStorage());
      const chat = onScreenChat();

      if (id === null || !beatDue(last, chat, Date.now())) {
        return;
      }

      last = { chat, at: Date.now() };
      void api.presence(id, chat);
    }

    function openRequested(event: MessageEvent): void {
      const chat = openChatRequest(event.data);

      if (chat !== null) {
        selectConversation(chat);
      }
    }

    void resync(api);
    navigator.serviceWorker.addEventListener("message", openRequested);
    navigator.serviceWorker.startMessages();
    document.addEventListener("visibilitychange", beat);
    window.addEventListener("popstate", beat);

    const timer = window.setInterval(beat, BEAT_MS);

    beat();

    return () => {
      navigator.serviceWorker.removeEventListener("message", openRequested);
      document.removeEventListener("visibilitychange", beat);
      window.removeEventListener("popstate", beat);
      window.clearInterval(timer);
    };
  }, [enabled]);
}
