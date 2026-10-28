import {
  fail,
  parseJsonText,
  readExact,
  readOptionalFlag,
  readOptionalStr,
} from "../contract/contract-reader.ts";

/* name and off are this device's own; off is only ever true or absent */
export type Pairing = { url: string; token: string; name?: string; off?: boolean };

/* claim: a one-use code still to trade for a token */
export type PairingParse =
  | { kind: "ok"; pairing: Pairing }
  | { kind: "claim"; url: string; code: string }
  | { kind: "invalid"; reason: string };

const STORAGE_KEY = "zenro.environments.v1";

type StorageGetter = () => Pick<Storage, "getItem" | "setItem">;

function readPairing(value: unknown, path: string): Pairing {
  const pairing = readExact(value, path, ["url", "token"], ["name", "off"]);
  const name = readOptionalStr(pairing, "name");

  return {
    url: pairing.str("url"),
    token: pairing.str("token"),
    ...(name === null ? {} : { name }),
    ...(readOptionalFlag(pairing, "off") ? { off: true } : {}),
  };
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
export function loadPairings(storage: StorageGetter): StoredPairings {
  let raw: string | null;

  try {
    raw = storage().getItem(STORAGE_KEY);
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

/* returns false when the browser refused to store */
export function savePairings(storage: StorageGetter, pairings: readonly Pairing[]): boolean {
  try {
    storage().setItem(STORAGE_KEY, JSON.stringify(pairings));
    return true;
  } catch (error) {
    console.warn("zenro: paired environments not saved", error);
    return false;
  }
}

/* accepts the link zenro serve prints */
export function parsePairingLink(text: string, currentOrigin: string): PairingParse {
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

/* same origin replaces the old token, keeps its label, and turns it on */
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
