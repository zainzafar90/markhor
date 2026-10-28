import { shellPart } from "./shell-bridge.ts";

export type ServerOffer = { kind: "known"; name: string } | { kind: "new"; defaultName: string };

export interface ShellServers {
  offer(address: string): Promise<unknown>;
  switchAndPair(address: string, name: string | null): Promise<unknown>;
}

/* null in browsers; only the desktop app can switch servers */
export function shellServers(): ShellServers | null {
  return shellPart<ShellServers>("servers", ["offer", "switchAndPair"]);
}

function textField(value: object, key: string): string | null {
  const field: unknown = Reflect.get(value, key);

  return typeof field === "string" && field !== "" ? field : null;
}

/* the app's answer is data, so check its shape */
export function readServerOffer(value: unknown): ServerOffer | null {
  if (typeof value !== "object" || value === null) {
    return null;
  }

  const kind: unknown = Reflect.get(value, "kind");
  const name = textField(value, "name");
  const defaultName = textField(value, "default_name");

  if (kind === "known" && name !== null) {
    return { kind, name };
  }

  if (kind === "new" && defaultName !== null) {
    return { kind, defaultName };
  }

  return null;
}
