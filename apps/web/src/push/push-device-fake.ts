import type { ApiResult } from "../api/markhor-api.ts";
import type { SettingStorage } from "../settings/device-storage.ts";
import type { PushApi } from "./push-api.ts";

export const SUBSCRIPTION_ID = "01920000-0000-7000-8000-00000000c001";

function uninitialized(): never {
  throw new Error("promise was not initialized");
}

export function deferred<T>(): { promise: Promise<T>; resolve(value: T): void } {
  let resolve: (value: T) => void = uninitialized;
  const promise = new Promise<T>((ready) => {
    resolve = ready;
  });

  return { promise, resolve };
}

export class PushDeviceFake {
  active = true;
  serverSubscribed = false;
  unsubscribeSucceeds = true;
  storageFails = false;
  readonly records = new Map<string, string>();
  key: () => Promise<ApiResult<string>> = async () => ({ kind: "ok", status: 200, value: "AQID" });
  save: () => Promise<ApiResult<string>> = async () => ({
    kind: "ok",
    status: 200,
    value: SUBSCRIPTION_ID,
  });
  readonly storage: SettingStorage = {
    getItem: (key) => this.records.get(key) ?? null,
    setItem: (key, value) => {
      if (this.storageFails) {
        throw new Error("storage full");
      }

      this.records.set(key, value);
    },
    removeItem: (key) => {
      this.records.delete(key);
    },
  };
  readonly api: PushApi = {
    publicKey: () => this.key(),
    subscribe: async () => {
      this.serverSubscribed = true;

      return this.save();
    },
    unsubscribe: async () => {
      this.serverSubscribed = false;

      return { kind: "ok", status: 200, value: { environment_id: SUBSCRIPTION_ID } };
    },
    presence: async () => ({ kind: "ok", status: 200, value: { environment_id: SUBSCRIPTION_ID } }),
  };

  install(): void {
    const subscription = {
      options: { applicationServerKey: new Uint8Array([1, 2, 3]).buffer },
      toJSON: () => ({
        endpoint: "https://push.test/device",
        keys: { p256dh: "key", auth: "auth" },
      }),
      unsubscribe: async () => {
        if (this.unsubscribeSucceeds) {
          this.active = false;
        }

        return this.unsubscribeSucceeds;
      },
    };
    const registration = {
      pushManager: {
        getSubscription: async () => (this.active ? subscription : null),
        subscribe: async () => {
          this.active = true;

          return subscription;
        },
      },
    };

    Object.defineProperty(globalThis, "window", {
      configurable: true,
      value: { localStorage: this.storage },
    });
    Object.defineProperty(globalThis, "Notification", {
      configurable: true,
      value: { permission: "granted", requestPermission: async () => "granted" },
    });
    Object.defineProperty(globalThis, "navigator", {
      configurable: true,
      value: {
        serviceWorker: {
          register: async () => registration,
          ready: Promise.resolve(registration),
          getRegistration: async () => registration,
        },
      },
    });
  }
}
