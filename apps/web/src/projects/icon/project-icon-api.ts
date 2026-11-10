import { json, projectPath, type HttpCall } from "../../api/http-call.ts";
import type { ApiResult } from "../../api/api-result.ts";
import { readOkReply, type OkReply } from "../../contract/conversation/reply-contract.ts";
import {
  readProjectIconChoices,
  type IconChoice,
  type ProjectIconChoices,
} from "./project-icon-contract.ts";

export type ProjectIconApi = {
  listProjectIcons(): Promise<ApiResult<ProjectIconChoices>>;
  /* null clears; server checks type, size */
  setProjectIcon(projectId: string, icon: IconChoice | null): Promise<ApiResult<OkReply>>;
};

export function createHttpProjectIconApi(call: HttpCall): ProjectIconApi {
  return {
    listProjectIcons: () => call("GET", "/v1/projects/icons", json(readProjectIconChoices)),
    setProjectIcon: (projectId, icon) =>
      call("POST", projectPath(projectId, "icon-choice"), json(readOkReply), { icon }),
  };
}
