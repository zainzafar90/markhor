import { deviceStorage } from "../markdown/code-run-setting.ts";
import { failed, type PushOutcome } from "./push-outcome.ts";
import type { PushApi } from "./push-api.ts";
import {
  decodeKey,
  deviceSubscription,
  subscribeBody,
  unsubscribeLocally,
} from "./push-browser.ts";
import {
  readPushConsent,
  savePushConsent,
  savePushRecord,
  savePushUncertain,
} from "./push-record.ts";

let revision = 0;
let pending = Promise.resolve();

function own(operation: () => Promise<PushOutcome>): Promise<PushOutcome> {
  const result = pending.then(operation);

  pending = result.then(
    () => {},
    () => {},
  );

  return result;
}

function current(at: number): boolean {
  return at === revision && readPushConsent(deviceStorage());
}

async function rollback(
  api: PushApi,
  id: string | null,
  result: PushOutcome,
): Promise<PushOutcome> {
  const stopped = await unsubscribeLocally();

  if (id !== null) {
    await api.unsubscribe(id);
  }

  if (!stopped) {
    savePushUncertain(deviceStorage(), true);

    return {
      kind: "unknown",
      message: "Notification delivery is uncertain. Try turning it off again.",
    };
  }

  savePushRecord(deviceStorage(), null);
  savePushUncertain(deviceStorage(), false);

  return result;
}

async function subscribeDevice(
  api: PushApi,
  at: number,
  firstEnable: boolean,
): Promise<PushOutcome> {
  if (!current(at)) {
    return { kind: "off" };
  }

  await navigator.serviceWorker.register("/push-worker.js");

  const registration = await navigator.serviceWorker.ready;
  const key = await api.publicKey();

  if (!current(at)) {
    return { kind: "off" };
  }

  if (key.kind !== "ok") {
    const result = failed(key);

    return firstEnable ? rollback(api, null, result) : result;
  }

  const body = subscribeBody(await deviceSubscription(registration, decodeKey(key.value)));

  if (!current(at)) {
    return rollback(api, null, { kind: "off" });
  }

  if (body === null) {
    return rollback(api, null, {
      kind: "failed",
      message: "The browser gave an incomplete subscription.",
    });
  }

  const saved = await api.subscribe(body);

  if (saved.kind !== "ok") {
    return rollback(api, null, failed(saved));
  }

  if (!current(at)) {
    return rollback(api, saved.value, { kind: "off" });
  }

  if (!savePushRecord(deviceStorage(), saved.value)) {
    return rollback(api, saved.value, {
      kind: "failed",
      message: "This device could not save its notification setting.",
    });
  }

  savePushUncertain(deviceStorage(), false);

  return { kind: "on", subscriptionId: saved.value };
}

/* prompt only from a tap; iOS requires it */
export function turnPushOn(api: PushApi, prompt: boolean): Promise<PushOutcome> {
  if (typeof Notification === "undefined") {
    return Promise.resolve({ kind: "failed", message: "This browser can't show notifications." });
  }

  if (!prompt && !readPushConsent(deviceStorage())) {
    return Promise.resolve({ kind: "off" });
  }

  const at = prompt ? ++revision : revision;
  const permission = prompt
    ? Notification.requestPermission()
    : Promise.resolve(Notification.permission);

  const consentSaved = !prompt || savePushConsent(deviceStorage(), true);

  return own(async () => {
    if (!consentSaved) {
      return rollback(api, null, {
        kind: "failed",
        message: "This device could not save its notification setting.",
      });
    }

    const granted = await permission;

    if (granted !== "granted") {
      if (prompt && at === revision) {
        savePushConsent(deviceStorage(), false);
      }

      return granted === "denied" ? { kind: "blocked" } : { kind: "off" };
    }

    try {
      const result = await subscribeDevice(api, at, prompt);

      if (prompt && at === revision && result.kind !== "on") {
        savePushConsent(deviceStorage(), false);
      }

      return result;
    } catch (error) {
      console.warn("zenro: push subscription failed", error);

      return rollback(api, null, {
        kind: "failed",
        message: "This browser could not subscribe to notifications.",
      });
    }
  });
}

/* the local unsubscribe is what stops pushes */
export function turnPushOff(api: PushApi, subscriptionId: string | null): Promise<PushOutcome> {
  revision += 1;
  savePushConsent(deviceStorage(), false);

  return own(() => rollback(api, subscriptionId, { kind: "off" }));
}

/* refused tokens stop delivery without a saved id */
export async function forgetPushDevice(): Promise<void> {
  revision += 1;
  savePushConsent(deviceStorage(), false);

  await own(async () => {
    if (!(await unsubscribeLocally())) {
      savePushUncertain(deviceStorage(), true);

      return { kind: "unknown", message: "This browser could not stop notifications." };
    }

    savePushRecord(deviceStorage(), null);
    savePushUncertain(deviceStorage(), false);

    return { kind: "off" };
  });
}
