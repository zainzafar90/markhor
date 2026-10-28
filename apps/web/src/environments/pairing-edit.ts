import { hostLabel, type Pairing } from "./environment-pairing.ts";

const NAME_LIMIT = 60;

export type NameCheck = { kind: "ok"; name: string | null } | { kind: "invalid"; reason: string };

/* a blank name goes back to the address label */
export function cleanServerName(text: string): NameCheck {
  const name = text.trim();

  if (name.length > NAME_LIMIT) {
    return { kind: "invalid", reason: `Use ${NAME_LIMIT} characters or fewer.` };
  }

  return { kind: "ok", name: name === "" ? null : name };
}

export function pairingName(pairing: Pairing): string {
  return pairing.name ?? hostLabel(pairing.url);
}

function without(pairing: Pairing, key: "name" | "off"): Pairing {
  const { [key]: _dropped, ...rest } = pairing;

  return rest;
}

function change(
  pairings: readonly Pairing[],
  url: string,
  edit: (pairing: Pairing) => Pairing,
): Pairing[] {
  return pairings.map((pairing) => (pairing.url === url ? edit(pairing) : pairing));
}

export function withName(
  pairings: readonly Pairing[],
  url: string,
  name: string | null,
): Pairing[] {
  return change(pairings, url, (pairing) =>
    name === null ? without(pairing, "name") : { ...pairing, name },
  );
}

export function withSwitchedOff(
  pairings: readonly Pairing[],
  url: string,
  off: boolean,
): Pairing[] {
  return change(pairings, url, (pairing) =>
    off ? { ...pairing, off: true } : without(pairing, "off"),
  );
}

/* off pairings keep their token but get no session */
export function activePairings(pairings: readonly Pairing[]): Pairing[] {
  return pairings.filter((pairing) => pairing.off !== true);
}
