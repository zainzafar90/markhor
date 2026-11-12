import type { PushSubscribeBody } from "./push-api.ts";

export function decodeKey(base64url: string): Uint8Array<ArrayBuffer> {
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

export function subscribeBody(subscription: PushSubscription): PushSubscribeBody | null {
  const { endpoint, keys } = subscription.toJSON();
  const p256dh = keys?.["p256dh"];
  const auth = keys?.["auth"];

  if (!endpoint || !p256dh || !auth) {
    return null;
  }

  return { endpoint, keys: { p256dh, auth } };
}

/* a slow first precache delays activation */
const READY_MS = 60_000;

/* a failed precache never activates a worker */
export async function activeRegistration(ms = READY_MS): Promise<ServiceWorkerRegistration> {
  let timer: ReturnType<typeof setTimeout> | undefined;
  const late = new Promise<never>((_resolve, reject) => {
    timer = setTimeout(() => reject(new Error(`no active service worker after ${ms} ms`)), ms);
  });

  try {
    return await Promise.race([navigator.serviceWorker.ready, late]);
  } finally {
    clearTimeout(timer);
  }
}

/* a subscription for an old key is dead */
export async function deviceSubscription(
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

/* the server prunes it on the next send */
export async function unsubscribeLocally(): Promise<boolean> {
  try {
    const registration = await navigator.serviceWorker?.getRegistration();
    const subscription = await registration?.pushManager.getSubscription();

    return (
      subscription === null || subscription === undefined || (await subscription.unsubscribe())
    );
  } catch (error) {
    console.warn("markhor: push unsubscribe failed", error);
    return false;
  }
}
