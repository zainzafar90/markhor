import { apiValue } from "../../api/api-value.ts";
import type { AppSession } from "../../app/app-session.ts";
import { envRootKey } from "../../environments/env-query-keys.ts";
import type { ProjectFile } from "./project-file-contract.ts";

export function projectFileQuery(session: AppSession, projectId: string) {
  return {
    queryKey: [...envRootKey(session.environment.key), "project-file", projectId],
    queryFn: (): Promise<ProjectFile> => apiValue(session, session.api.getProjectFile(projectId)),
    staleTime: 30_000,
  };
}
