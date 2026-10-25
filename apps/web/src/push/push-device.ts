import type { ApiResult } from "../api/zenro-api.ts";
import { deviceStorage } from "../markdown/code-run-setting.ts";
import type { PushApi, PushSubscribeBody } from "./push-api.ts";
import { readPushRecord, savePushRecord } from "./push-record.ts";

export type PushOutcome =
  | { kind: "on"; subscriptionId: string }
  | { kind: "off" }
  | { kind: "blocked" }
  | { kind: "failed"; message: string };

const WORKER_URL = "/push-worker.js";

function failed(result: ApiResult<unknown>): PushOutcome {
  if (result.kind === "rejected") {
    return { kind: "failed", message: result.error.message };
  }

  return {
    kind: "failed",
    message: result.kind === "unknown" ? result.reason : "unexpected reply",
  };
}

function decodeKey(base64url: string): Uint8Array<ArrayBuffer> {
  const base64 = base64url.replaceAll("-", "+").replaceAll("_", "/");
  const binary = atob(base64.padEnd(Math.ceil(base64.length / 4) * 4, "="));
  const bytes = new Uint8Array(binary.length);

  for (let index = 0; index < binary.length; index += 1) {
    bytes[index] = binary.charCodeAt(index);
  }

  return bytes;
}

function sameKey(current: ArrayBuffer | null, wanted: Uint8Array): boolean {
  if (current === null || current.byteLength !== wanted.length) {
    return false;
  }

  const bytes = new Uint8Array(current);

  return wanted.every((byte, index) => bytes[index] === byte);
}

function subscribeBody(subscription: PushSubscription): PushSubscribeBody | null {
  const { endpoint, keys } = subscription.toJSON();
  const p256dh = keys?.["p256dh"];
  const auth = keys?.["auth"];

  if (!endpoint || !p256dh || !auth) {
    return null;
  }

  return { endpoint, keys: { p256dh, auth } };
}

/* a subscription for an old key is dead */
async function deviceSubscription(
  registration: ServiceWorkerRegistration,
  key: Uint8Array<ArrayBuffer>,
): Promise<PushSubscription> {
  const current = await registration.pushManager.getSubscription();

  if (current !== null && sameKey(current.options.applicationServerKey, key)) {
    return current;
  }

  await current?.unsubscribe();

  return registration.pushManager.subscribe({ userVisibleOnly: true, applicationServerKey: key });
}

async function subscribeDevice(api: PushApi): Promise<PushOutcome> {
  await navigator.serviceWorker.register(WORKER_URL);

  const registration = await navigator.serviceWorker.ready;
  const key = await api.publicKey();

  if (key.kind !== "ok") {
    return failed(key);
  }

  const body = subscribeBody(await deviceSubscription(registration, decodeKey(key.value)));

  if (body === null) {
    return { kind: "failed", message: "The browser gave an incomplete subscription." };
  }

  const saved = await api.subscribe(body);

  return saved.kind === "ok" ? { kind: "on", subscriptionId: saved.value } : failed(saved);
}

/* prompt only from a tap; iOS requires it */
export async function turnPushOn(api: PushApi, prompt: boolean): Promise<PushOutcome> {
  if (typeof Notification === "undefined") {
    return { kind: "failed", message: "This browser can't show notifications." };
  }

  const permission = prompt ? await Notification.requestPermission() : Notification.permission;

  if (permission !== "granted") {
    return permission === "denied" ? { kind: "blocked" } : { kind: "off" };
  }

  try {
    return await subscribeDevice(api);
  } catch (error) {
    console.warn("zenro: push subscription failed", error);
    return { kind: "failed", message: "This browser could not subscribe to notifications." };
  }
}

/* the server prunes it on the next send */
async function unsubscribeLocally(): Promise<boolean> {
  try {
    const registration = await navigator.serviceWorker?.getRegistration();
    const subscription = await registration?.pushManager.getSubscription();

    await subscription?.unsubscribe();
    return true;
  } catch (error) {
    console.warn("zenro: push unsubscribe failed", error);
    return false;
  }
}

/* the local unsubscribe is what stops pushes */
export async function turnPushOff(api: PushApi, subscriptionId: string): Promise<PushOutcome> {
  const removed = await api.unsubscribe(subscriptionId);

  if (removed.kind !== "ok") {
    console.warn("zenro: server kept the push subscription; it expires on next send", removed);
  }

  if (!(await unsubscribeLocally())) {
    return { kind: "failed", message: "This browser could not turn notifications off." };
  }

  return { kind: "off" };
}

/* a refused token must stop lock-screen pushes too */
export async function forgetPushDevice(): Promise<void> {
  if (readPushRecord(deviceStorage()) === null) {
    return;
  }

  if (await unsubscribeLocally()) {
    savePushRecord(deviceStorage(), null);
  }
}
