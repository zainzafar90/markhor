import { useQuery } from "@tanstack/react-query";
import { useMemo } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import type { Project } from "../contract/workspace/project-contract.ts";
import { conversationsQuery } from "../conversations/use-conversations.ts";
import { projectsQuery } from "../projects/use-projects.ts";
import type { TargetNames } from "./schedule-run-text.ts";

export type LoadedList<T> =
  | { kind: "loading" }
  | { kind: "failed"; message: string }
  | { kind: "ready"; items: readonly T[] };

export type ScheduleNames = {
  names: TargetNames;
  chats: LoadedList<ConversationSummary>;
  projects: LoadedList<Project>;
};

function loaded<T>(query: { data: readonly T[] | undefined; error: Error | null }): LoadedList<T> {
  if (query.data !== undefined) {
    return { kind: "ready", items: query.data };
  }

  return query.error === null
    ? { kind: "loading" }
    : { kind: "failed", message: query.error.message };
}

export function useScheduleNames(session: AppSession): ScheduleNames {
  const chats = useQuery(conversationsQuery(session));
  const projects = useQuery(projectsQuery(session, "", 1));
  const chatData = chats.data;
  const projectData = projects.data?.projects;

  return useMemo(
    (): ScheduleNames => ({
      names: {
        chatTitle: (id) => chatData?.find((chat) => chat.conversation_id === id)?.title ?? null,
        projectName: (id) =>
          projectData?.find((project) => project.project_id === id)?.name ?? null,
      },
      chats: loaded({ data: chatData, error: chats.error }),
      projects: loaded({ data: projectData, error: projects.error }),
    }),
    [chatData, projectData, chats.error, projects.error],
  );
}
