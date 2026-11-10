import { readExact } from "../contract/contract-reader.ts";

export const TAILNET_PHASES = [
  "not_installed",
  "not_logged_in",
  "stopped",
  "https_disabled",
  "port_taken",
  "unavailable",
  "off",
  "on",
] as const;

export type TailnetPhase = (typeof TAILNET_PHASES)[number];

export type TailnetHttps = {
  phase: TailnetPhase;
  address: string | null;
  message: string | null;
};

/* the address becomes a link: https only */
function readAddress(address: string | null): string | null {
  if (address !== null && !/^https:\/\/[a-z0-9.-]+$/i.test(address)) {
    throw new Error("tailnet.address: expected an https address");
  }

  return address;
}

export function readTailnetHttps(value: unknown): TailnetHttps {
  const reader = readExact(value, "tailnet", ["phase", "address", "message"]);

  return {
    phase: reader.oneOf("phase", TAILNET_PHASES),
    address: readAddress(reader.nullableStr("address")),
    message: reader.nullableStr("message"),
  };
}
