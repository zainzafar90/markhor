import { inDesktopApp } from "../../shell/shell-bridge.ts";
import { openIdb } from "../../ui/browser-idb-open.ts";
import type { ProofKey } from "./proof-build.ts";

const DB_NAME = "markhor-device-keys";
const STORE = "keys";
const ALGORITHM = { name: "ECDSA", namedCurve: "P-256" };

type KeyPort = {
  read(deviceId: string): Promise<CryptoKeyPair | null>;
  /* false: another tab stored one first */
  add(deviceId: string, pair: CryptoKeyPair): Promise<boolean>;
};

const loaded = new Map<string, Promise<ProofKey>>();
let port: Promise<KeyPort | null> | null = null;
let logged = false;

function isPair(value: unknown): value is CryptoKeyPair {
  return (
    typeof value === "object" &&
    value !== null &&
    "privateKey" in value &&
    value.privateKey instanceof CryptoKey &&
    "publicKey" in value &&
    value.publicKey instanceof CryptoKey
  );
}

function settled(pending: IDBRequest): Promise<unknown> {
  return new Promise((resolve, reject) => {
    pending.addEventListener("success", () => resolve(pending.result));
    pending.addEventListener("error", () => reject(pending.error));
  });
}

function portFor(db: IDBDatabase): KeyPort {
  const store = (mode: IDBTransactionMode): IDBObjectStore =>
    db.transaction(STORE, mode).objectStore(STORE);

  return {
    async read(deviceId) {
      const value = await settled(store("readonly").get(deviceId));

      return isPair(value) ? value : null;
    },
    async add(deviceId, pair) {
      try {
        await settled(store("readwrite").add(pair, deviceId));
        return true;
      } catch (error) {
        if (error instanceof DOMException && error.name === "ConstraintError") {
          return false;
        }

        throw error;
      }
    },
  };
}

function logOnce(reason: unknown): null {
  if (!logged) {
    logged = true;
    console.info("markhor: this browser cannot sign requests; device stays unbound", reason);
  }

  return null;
}

function openPort(): Promise<KeyPort | null> {
  port ??= openIdb({
    factory: globalThis.indexedDB,
    name: DB_NAME,
    version: 1,
    upgrade: (db) => db.createObjectStore(STORE),
    portFor,
    unavailable: logOnce,
  });

  return port;
}

async function toProofKey(pair: CryptoKeyPair): Promise<ProofKey> {
  const jwk = await crypto.subtle.exportKey("jwk", pair.publicKey);

  if (typeof jwk.x !== "string" || typeof jwk.y !== "string") {
    throw new Error("the public key has no P-256 point");
  }

  return { privateKey: pair.privateKey, jwk: { kty: "EC", crv: "P-256", x: jwk.x, y: jwk.y } };
}

async function loadOrCreate(keys: KeyPort, deviceId: string): Promise<ProofKey> {
  const found = await keys.read(deviceId);

  if (found !== null) {
    return toProofKey(found);
  }

  /* private half never leaves WebCrypto */
  const fresh = await crypto.subtle.generateKey(ALGORITHM, false, ["sign", "verify"]);

  if (await keys.add(deviceId, fresh)) {
    return toProofKey(fresh);
  }

  const winner = await keys.read(deviceId);

  if (winner === null) {
    throw new Error("the stored device key vanished");
  }

  return toProofKey(winner);
}

/* null: unbound; shells share the token natively */
export async function browserProofKey(deviceId: string): Promise<ProofKey | null> {
  if (inDesktopApp()) {
    return null;
  }

  if (globalThis.crypto?.subtle === undefined) {
    return logOnce("WebCrypto is unavailable");
  }

  const keys = await openPort();

  if (keys === null) {
    return null;
  }

  const pending = loaded.get(deviceId) ?? loadOrCreate(keys, deviceId);

  loaded.set(deviceId, pending);

  try {
    return await pending;
  } catch (error) {
    loaded.delete(deviceId);
    return logOnce(error);
  }
}
