import { readExact, readUuid } from "../contract-reader.ts";
import { readHarness, type Harness } from "./harness-contract.ts";

export type ModelFavourite = { harness: Harness; model: string };

/* desired state, so two clients never cancel */
export type SetModelFavourite = ModelFavourite & { favourite: boolean };

/* oldest first */
export type ModelFavourites = { environment_id: string; favourites: ModelFavourite[] };

function readFavourite(value: unknown, path: string): ModelFavourite {
  const favourite = readExact(value, path, ["harness", "model"]);

  return {
    harness: readHarness(favourite.raw("harness"), `${path}.harness`),
    model: favourite.str("model"),
  };
}

export function readModelFavourites(value: unknown): ModelFavourites {
  const reply = readExact(value, "favourites", ["environment_id", "favourites"]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    favourites: reply
      .list("favourites")
      .map((item, index) => readFavourite(item, `favourites.favourites[${index}]`)),
  };
}

export function readSetModelFavourite(value: unknown): SetModelFavourite {
  const body = readExact(value, "set_favourite", ["harness", "model", "favourite"]);

  return {
    harness: readHarness(body.raw("harness"), "set_favourite.harness"),
    model: body.str("model"),
    favourite: body.bool("favourite"),
  };
}
