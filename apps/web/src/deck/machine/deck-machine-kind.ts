export type MachineKind = "personal" | "server";

/* servers send no OS; name only */
const PERSONAL_NAME = /mac|book|imac|laptop|desktop/i;

/* else it reads as a server */
export function machineKind(label: string): MachineKind {
  return PERSONAL_NAME.test(label) ? "personal" : "server";
}

export function machineNote(label: string): string {
  return `Runs on ${label}`;
}

type EnvironmentLike = { environment: { key: string; label: string; current: boolean } };

/* null on this machine or unknown */
export function remoteMachine(sessions: readonly EnvironmentLike[], envKey: string): string | null {
  const session = sessions.find((each) => each.environment.key === envKey);

  return session === undefined || session.environment.current ? null : session.environment.label;
}
