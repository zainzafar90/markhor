import type { EnvironmentRef } from "../app/app-session.ts";
import type { Pairing } from "../environments/environment-pairing.ts";
import { pairingName } from "../environments/pairing-edit.ts";

/* current serves this page; a peer comes through its hub */
export type ServerKind = "current" | "peer" | "paired";

export type ServerRow = {
  key: string;
  name: string;
  address: string;
  kind: ServerKind;
  off: boolean;
  /* paired only: this device's saved pairing */
  pairing: Pairing | null;
};

function liveRow(ref: EnvironmentRef, pairing: Pairing | null, currentOrigin: string): ServerRow {
  if (ref.current) {
    return {
      key: ref.key,
      name: ref.label,
      address: currentOrigin,
      kind: "current",
      off: false,
      pairing: null,
    };
  }

  const paired = pairing !== null;

  return {
    key: ref.key,
    name: ref.label,
    address: paired ? pairing.url : ref.key,
    kind: paired ? "paired" : "peer",
    off: false,
    pairing,
  };
}

function offRow(pairing: Pairing): ServerRow {
  return {
    key: pairing.url,
    name: pairingName(pairing),
    address: pairing.url,
    kind: "paired",
    off: true,
    pairing,
  };
}

/* live sessions first, then paired servers switched off */
export function buildServerRows(
  sessions: readonly { environment: EnvironmentRef }[],
  pairings: readonly Pairing[],
  currentOrigin: string,
): ServerRow[] {
  const others = pairings.filter((pairing) => pairing.url !== currentOrigin);
  const live = sessions.map(({ environment }) =>
    liveRow(
      environment,
      others.find((pairing) => pairing.url === environment.key) ?? null,
      currentOrigin,
    ),
  );

  return [...live, ...others.filter((pairing) => pairing.off === true).map(offRow)];
}

export function canManage(row: ServerRow): boolean {
  return row.kind === "paired";
}
