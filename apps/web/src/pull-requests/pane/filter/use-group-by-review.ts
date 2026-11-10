import { useState } from "react";

import { deviceStorage } from "../../../settings/device-storage.ts";
import { readGroupByReview, writeGroupByReview } from "./pr-review-group.ts";

export function useGroupByReview(): [boolean, (on: boolean) => void] {
  const [on, setOn] = useState(() => readGroupByReview(deviceStorage()));

  return [
    on,
    (next) => {
      writeGroupByReview(deviceStorage(), next);
      setOn(next);
    },
  ];
}
