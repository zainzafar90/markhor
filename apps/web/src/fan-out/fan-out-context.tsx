import { createContext, useContext } from "react";

import type { FanOut } from "./use-fan-out.ts";

/* null outside a composer: compare is not offered there */
export const FanOutContext = createContext<FanOut | null>(null);

export function useFanOutContext(): FanOut | null {
  return useContext(FanOutContext);
}
