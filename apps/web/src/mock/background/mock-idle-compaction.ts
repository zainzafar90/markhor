import type { ApiResult } from "../../api/api-result.ts";
import type { IdleCompactionApi } from "../../cache-notice/idle-compaction-api.ts";
import type {
  IdleCompactionMode,
  IdleCompactionReply,
} from "../../contract/cache/idle-compaction-contract.ts";
import type { MockJournal } from "../mock-journal.ts";
import { ok, type Run } from "../mock-reply.ts";

export function mockIdleCompactionApi(
  journal: MockJournal,
  read: Run,
  write: Run,
): IdleCompactionApi {
  let mode: IdleCompactionMode = "on_return";

  const reply = (): ApiResult<IdleCompactionReply> =>
    ok(200, { environment_id: journal.environmentId, mode });

  return {
    getIdleCompaction: () => read(reply),
    setIdleCompaction: (next) =>
      write(() => {
        mode = next;

        return reply();
      }),
  };
}
