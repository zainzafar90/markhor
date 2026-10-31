import { json, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/markhor-api.ts";
import {
  readModelFavourites,
  type ModelFavourites,
  type SetModelFavourite,
} from "../contract/agent/model-favourites-contract.ts";

export type FavouritesApi = {
  listFavourites(): Promise<ApiResult<ModelFavourites>>;
  setFavourite(body: SetModelFavourite): Promise<ApiResult<ModelFavourites>>;
};

export function createHttpFavouritesApi(call: HttpCall): FavouritesApi {
  return {
    listFavourites: () => call("GET", "/v1/models/favourites", json(readModelFavourites)),
    setFavourite: (body) => call("POST", "/v1/models/favourites", json(readModelFavourites), body),
  };
}
