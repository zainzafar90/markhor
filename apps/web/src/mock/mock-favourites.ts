import type { ApiResult } from "../api/zenro-api.ts";
import type { ModelFavourite } from "../contract/model-favourites-contract.ts";
import type { FavouritesApi } from "../models/favourites-api.ts";
import { withFavourite } from "../models/model-favourites.ts";
import type { MockJournal } from "./mock-journal.ts";
import { ok } from "./mock-reply.ts";

type Run = <T>(run: () => ApiResult<T>) => Promise<ApiResult<T>>;

/* per server, like the real table */
export function mockFavouritesApi(journal: MockJournal, read: Run, write: Run): FavouritesApi {
  let favourites: ModelFavourite[] = [{ harness: "claude", model: "sonnet" }];
  const reply = () => ok(200, { environment_id: journal.environmentId, favourites });

  return {
    listFavourites: () => read(reply),
    setFavourite: (body) =>
      write(() => {
        favourites = withFavourite(favourites, body);

        return reply();
      }),
  };
}
