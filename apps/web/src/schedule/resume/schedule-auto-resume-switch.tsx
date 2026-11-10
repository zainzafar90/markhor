import { useQueryClient } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import { useAppSession } from "../../app/app-context.tsx";
import { useChatMarks } from "../../conversations/use-chat-marks.ts";
import { useConversations } from "../../conversations/use-conversations.ts";
import { SettingsSwitch } from "../../settings/page/settings-switch.tsx";
import { resumeOfferKey } from "../schedule-queries.ts";

/* per chat; the server arms or disarms it */
export function AutoResumeSwitch(props: { conversationId: string }): ReactElement {
  const session = useAppSession();
  const client = useQueryClient();
  const mark = useChatMarks();
  const chats = useConversations();
  const [failed, setFailed] = useState(false);
  const [pending, setPending] = useState(false);
  const envKey = session.environment.key;
  const chat = chats.data?.find((item) => item.conversation_id === props.conversationId);
  const on = chat?.marks.auto_resume === true;

  function change(next: boolean): void {
    setFailed(false);
    setPending(true);
    void mark(envKey, props.conversationId, { mark: "auto_resume", auto_resume: next })
      .then(async (saved) => {
        setFailed(!saved);
        await client.invalidateQueries({ queryKey: resumeOfferKey(envKey, props.conversationId) });
      })
      .finally(() => setPending(false));
  }

  return (
    <span className="schedule-auto-resume">
      <SettingsSwitch
        label="Resume this chat automatically when the limit resets"
        checked={on}
        disabled={chat === undefined || pending}
        onChange={change}
      />
      <span className="schedule-resume-text" aria-hidden="true">
        Auto-resume
      </span>
      {failed && (
        <span className="message-error" role="alert">
          Auto-resume did not change
        </span>
      )}
    </span>
  );
}
