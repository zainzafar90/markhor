import { useQuery } from "@tanstack/react-query";
import type { ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { ClockIcon } from "../art/icon.tsx";
import { Tooltip } from "../ui/tooltip.tsx";
import { formatInstant } from "./schedule-describe.ts";
import { scheduleListQuery } from "./schedule-queries.ts";
import { chatClockLabel, nextRunForChat } from "./schedule-task-status.ts";
import "../styles/schedule-inline.css";

export function ScheduleChatClock(props: { conversationId: string }): ReactElement | null {
  const session = useAppSession();
  const query = useQuery(scheduleListQuery(session, "passive"));
  const task = query.data ? nextRunForChat(query.data.tasks, props.conversationId) : null;

  if (task === null || task.next_due_at === null) {
    return null;
  }

  const label = chatClockLabel(task);

  return (
    <Tooltip label={label}>
      <span className="schedule-clock" role="img" tabIndex={0} aria-label={label}>
        <ClockIcon size={16} />
        <span className="schedule-clock-text tabular" aria-hidden="true">
          {formatInstant(task.next_due_at, task.time_zone)}
        </span>
      </span>
    </Tooltip>
  );
}
