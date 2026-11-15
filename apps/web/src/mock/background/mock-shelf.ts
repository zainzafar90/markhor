import type { ApiResult } from "../../api/api-result.ts";
import type { ShelfReply, ShelfSetting } from "../../contract/cache/shelf-contract.ts";
import type { ShelfApi } from "../../sidebar/shelve/shelf-api.ts";
import type { MockJournal } from "../mock-journal.ts";
import { ok, type Run } from "../mock-reply.ts";

const DEFAULTS: ShelfSetting = { after: "3", keep_open_prs: true };

export function mockShelfApi(journal: MockJournal, read: Run, write: Run): ShelfApi {
  let saved: ShelfSetting | null = null;

  const reply = (): ApiResult<ShelfReply> =>
    ok(200, {
      environment_id: journal.environmentId,
      configured: saved !== null,
      ...(saved ?? DEFAULTS),
    });

  return {
    getShelf: () => read(reply),
    setShelf: (next) =>
      write(() => {
        saved = next;

        return reply();
      }),
  };
}
