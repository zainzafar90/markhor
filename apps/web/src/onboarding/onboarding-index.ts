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
