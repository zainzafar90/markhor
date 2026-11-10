import { createHttpCall, json } from "../api/http-call.ts";
import type { ApiResult } from "../api/api-result.ts";
import { readStoredToken } from "../auth/auth-token.ts";
import { withDeviceProof } from "../auth/proof/proof-fetch.ts";
import { readExact, readUuid } from "../contract/contract-reader.ts";
import { readOkReply, type OkReply } from "../contract/conversation/reply-contract.ts";
import type { PresenceBody } from "./push-presence.ts";

/* PushSubscription.toJSON() minus expirationTime */
export type PushSubscribeBody = { endpoint: string; keys: { p256dh: string; auth: string } };

export type PushApi = {
  publicKey(): Promise<ApiResult<string>>;
  subscribe(body: PushSubscribeBody): Promise<ApiResult<string>>;
  unsubscribe(subscriptionId: string): Promise<ApiResult<OkReply>>;
  presence(body: PresenceBody): Promise<ApiResult<OkReply>>;
};

function readKey(value: unknown): string {
  return readExact(value, "push_key", ["environment_id", "public_key"]).str("public_key");
}

function readSubscribed(value: unknown): string {
  return readUuid(
    readExact(value, "subscribed", ["environment_id", "subscription_id"]),
    "subscription_id",
  );
}

/* only the server serving this page */
export function createPushApi(): PushApi {
  const call = createHttpCall(
    { baseUrl: "", token: readStoredToken },
    withDeviceProof(globalThis.fetch.bind(globalThis)),
  );

  return {
    publicKey: () => call("GET", "/v1/push/key", json(readKey)),
    subscribe: (body) => call("POST", "/v1/push/subscriptions", json(readSubscribed), body),
    unsubscribe: (id) =>
      call(
        "POST",
        `/v1/push/subscriptions/${encodeURIComponent(id)}/remove`,
        json(readOkReply),
        {},
      ),
    presence: (body) => call("POST", "/v1/push/presence", json(readOkReply), body),
  };
}
