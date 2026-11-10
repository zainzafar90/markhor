import type { TailnetApi } from "../tailnet/tailnet-api.ts";
import type { TailnetHttps } from "../tailnet/tailnet-contract.ts";
import { ok, type Run } from "../mock/mock-reply.ts";

const ADDRESS = "https://demo.tail1.ts.net";

export function mockTailnetApi(read: Run, write: Run): TailnetApi {
  let state: TailnetHttps = { phase: "off", address: ADDRESS, message: null };
  const set = (phase: "on" | "off") => () => {
    state = { phase, address: ADDRESS, message: null };

    return ok(200, state);
  };

  return {
    getTailnetHttps: () => read(() => ok(200, state)),
    turnOnTailnetHttps: () => write(set("on")),
    turnOffTailnetHttps: () => write(set("off")),
  };
}
