import {
  fail,
  parseJsonText,
  readExact,
  readOptionalFlag,
  readOptionalStr,
  type Reader,
} from "../contract/contract-reader.ts";

import { inMobileApp, MOBILE_PAIRING_DISABLED } from "../shell/mobile-shell.ts";
import {
  blankHeldTokens,
  settlePairedTokens,
  withHeldTokens,
} from "./paired-token/paired-token-vault.ts";

/* routes: extra addresses; last: the one that worked */
export type Pairing = {
  url: string;
  token: string;
  name?: string;
  off?: boolean;
  routes?: readonly string[];
  last?: string;
};

/* claim: one-use code still to trade for token */
type PairingParse =
  | { kind: "ok"; pairing: Pairing }
  | { kind: "claim"; url: string; code: string }
  | { kind: "invalid"; reason: string };

export const PAIRINGS_KEY = "markhor.environments.v2";

type StorageGetter = () => Pick<Storage, "getItem" | "setItem">;

function readPairing(value: unknown, path: string): Pairing {
  const pairing = readExact(value, path, ["url", "token"], ["name", "off", "routes", "last"]);
  const name = readOptionalStr(pairing, "name");
  const last = readOptionalStr(pairing, "last");
  const routes = readRoutes(pairing, path);

  return {
    url: pairing.str("url"),
    token: pairing.str("token"),
    ...(name === null ? {} : { name }),
    ...(readOptionalFlag(pairing, "off") ? { off: true } : {}),
    ...(routes.length === 0 ? {} : { routes }),
    ...(last === null ? {} : { last }),
  };
}

function readRoutes(pairing: Reader, path: string): string[] {
  if (pairing.raw("routes") === undefined) {
    return [];
  }

  return pairing
    .list("routes")
    .map((route, index) =>
      typeof route === "string" ? route : fail(`${path}.routes[${index}]`, "expected string"),
    );
}

function readPairings(value: unknown): Pairing[] {
  if (!Array.isArray(value)) {
    return fail("pairings", "expected array");
  }

  return value.map((item, index) => readPairing(item, `pairings[${index}]`));
}

export type StoredPairings =
  | { kind: "ok"; pairings: Pairing[] }
  | { kind: "unreadable"; reason: string };

/* storage can throw or hold junk */
export function loadRawPairings(storage: StorageGetter): StoredPairings {
  if (inMobileApp()) {
    return { kind: "ok", pairings: [] };
  }

  let raw: string | null;

  try {
    raw = storage().getItem(PAIRINGS_KEY);
  } catch (error) {
    return { kind: "unreadable", reason: error instanceof Error ? error.message : "blocked" };
  }

  if (raw === null) {
    return { kind: "ok", pairings: [] };
  }

  const parsed = parseJsonText(readPairings, raw);

  return parsed.ok
    ? { kind: "ok", pairings: parsed.value }
    : { kind: "unreadable", reason: parsed.error };
}

export function loadPairings(storage: StorageGetter): StoredPairings {
  const stored = loadRawPairings(storage);

  return stored.kind === "ok" ? { kind: "ok", pairings: withHeldTokens(stored.pairings) } : stored;
}

/* Mac: drop WebView copy after read-back */
async function settleThenRewrite(storage: StorageGetter, pairings: readonly Pairing[]) {
  if (!(await settlePairedTokens(pairings, () => loadRawPairings(storage)))) {
    return;
  }

  const stored = loadPairings(storage);

  if (stored.kind === "ok") {
    savePairings(storage, stored.pairings);
  }
}

/* false when the browser refused to store */
export function savePairings(storage: StorageGetter, pairings: readonly Pairing[]): boolean {
  if (inMobileApp()) {
    return false;
  }

  try {
    storage().setItem(PAIRINGS_KEY, JSON.stringify(blankHeldTokens(pairings)));
    void settleThenRewrite(storage, pairings);
    return true;
  } catch (error) {
    console.warn("markhor: paired environments not saved", error);
    return false;
  }
}

/* accepts the link markhor serve prints */
export function parsePairingLink(text: string, currentOrigin: string): PairingParse {
  if (inMobileApp()) {
    return { kind: "invalid", reason: MOBILE_PAIRING_DISABLED };
  }

  let url: URL;

  try {
    url = new URL(text.trim());
  } catch {
    return { kind: "invalid", reason: "Paste the whole link, starting with https://." };
  }

  const fragment = new URLSearchParams(url.hash.slice(1));
  const token = fragment.get("token")?.trim() ?? "";
  const code = fragment.get("pair")?.trim() ?? "";

  if (url.protocol !== "https:" && url.protocol !== "http:") {
    return { kind: "invalid", reason: "The link must start with https:// or http://." };
  }

  if (token === "" && code === "") {
    return { kind: "invalid", reason: "The link has no #pair= or #token= part." };
  }

  if (url.origin === currentOrigin) {
    return { kind: "invalid", reason: "That link is for this server, which is already here." };
  }

  return code === ""
    ? { kind: "ok", pairing: { url: url.origin, token } }
    : { kind: "claim", url: url.origin, code };
}

/* same origin keeps the label and turns on */
export function withPairing(pairings: readonly Pairing[], next: Pairing): Pairing[] {
  const name = pairings.find((pairing) => pairing.url === next.url)?.name;
  const kept = name === undefined ? next : { ...next, name };

  return [...pairings.filter((pairing) => pairing.url !== next.url), kept];
}

export function withoutPairing(pairings: readonly Pairing[], url: string): Pairing[] {
  return pairings.filter((pairing) => pairing.url !== url);
}

/* an IP's first part names nothing */
function isIpHost(hostname: string): boolean {
  return hostname.startsWith("[") || /^\d{1,3}(\.\d{1,3}){3}$/.test(hostname);
}

export function hostLabel(url: string): string {
  try {
    const { hostname } = new URL(url);

    return isIpHost(hostname) ? hostname : (hostname.split(".")[0] ?? url);
  } catch {
    return url;
  }
}
