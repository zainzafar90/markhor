import type { OnboardingProjectItem } from "./onboarding-project.tsx";

/* the slice of a workspace snapshot setup reads */
export type EnvFacts = {
  key: string;
  label: string;
  projects: readonly { project_id: string; name: string }[] | null;
  chats: readonly { conversation_id: string }[] | null;
};

export function projectsOf(envs: readonly EnvFacts[]): OnboardingProjectItem[] {
  return envs.flatMap((env) =>
    (env.projects ?? []).map((project) => ({
      envKey: env.key,
      envLabel: env.label,
      projectId: project.project_id,
      name: project.name,
    })),
  );
}

/* a null list is unread, not empty */
export function projectsKnown(envs: readonly EnvFacts[]): boolean {
  return envs.every((env) => env.projects !== null);
}

/* a terminal belongs to a chat, so Sign in needs one on that machine */
export function firstChatIds(envs: readonly EnvFacts[]): ReadonlyMap<string, string> {
  return new Map(
    envs.flatMap((env) => {
      const first = env.chats?.[0];

      return first === undefined ? [] : [[env.key, first.conversation_id] as const];
    }),
  );
}
