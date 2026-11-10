import type { MockJournal } from "../../mock/mock-journal.ts";
import { ok, type Run, type RunAsync } from "../../mock/mock-reply.ts";
import type { ProjectIconApi } from "./project-icon-api.ts";
import type { IconChoice } from "./project-icon-contract.ts";

export function mockProjectIconApi(
  journal: MockJournal,
  read: Run,
  write: RunAsync,
): ProjectIconApi {
  const chosen = new Map<string, IconChoice>();

  return {
    listProjectIcons: () =>
      read(() =>
        ok(200, {
          environment_id: journal.environmentId,
          icons: [...chosen].map(([project_id, icon]) => ({ project_id, icon })),
        }),
      ),
    setProjectIcon: (projectId, icon) =>
      write(() => {
        if (icon === null) {
          chosen.delete(projectId);
        } else {
          chosen.set(projectId, icon);
        }

        return ok(200, { environment_id: journal.environmentId });
      }),
  };
}
