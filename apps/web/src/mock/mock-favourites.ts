import type { ModelFavourite } from "../contract/agent/model-favourites-contract.ts";
import type { FavouritesApi } from "../models/favourites-api.ts";
import { withFavourite } from "../models/model-favourites.ts";
import type { MockJournal } from "./mock-journal.ts";
import { ok, type Run } from "./mock-reply.ts";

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
