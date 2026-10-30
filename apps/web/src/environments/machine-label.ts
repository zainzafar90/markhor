import type { EnvironmentRef } from "../app/app-session.ts";
import type { Pairing } from "./environment-pairing.ts";

const LABEL_LIMIT = 60;

function cleanName(name: string | null): string | null {
  const text = (name ?? "")
    .replace(/\p{Cc}/gu, "")
    .trim()
    .slice(0, LABEL_LIMIT);

  return text === "" ? null : text;
}

/* a pairing name the user chose always wins */
export function machineLabeled<S extends { environment: EnvironmentRef }>(
  session: S,
  machineName: string | null,
  pairings: readonly Pairing[],
): S {
  const { environment } = session;
  const named = pairings.some((pairing) => pairing.url === environment.key && pairing.name);
  const name = cleanName(machineName);

  if (name === null || named || environment.machine?.kind === "peer") {
    return session;
  }

  if (environment.label === name) {
    return session;
  }

  return { ...session, environment: { ...environment, label: name } };
}

/* null where a server sent no usable name */
export function parseMachineNames(json: string): (string | null)[] {
  const parsed: unknown = JSON.parse(json);

  if (!Array.isArray(parsed)) {
    return [];
  }

  return parsed.map((item) => (typeof item === "string" ? item : null));
}
