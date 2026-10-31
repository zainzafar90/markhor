import { readExact, readNullableUuid, readUuid } from "../contract-reader.ts";

export const PEER_STATUSES = ["online", "offline", "rejected"] as const;

export type PeerStatus = (typeof PEER_STATUSES)[number];

/* a machine the hub forwards to */
export type PeerInfo = {
  peer_id: string;
  status: PeerStatus;
  peer_environment_id: string | null;
};

export type PeerList = { environment_id: string; peers: PeerInfo[] };

export type PairClaim = { code: string };

/* token is shown once; the server keeps a hash */
export type PairedDevice = { environment_id: string; device_id: string; token: string };

function readPeer(value: unknown, path: string): PeerInfo {
  const peer = readExact(value, path, ["peer_id", "status", "peer_environment_id"]);

  return {
    peer_id: peer.str("peer_id"),
    status: peer.oneOf("status", PEER_STATUSES),
    peer_environment_id: readNullableUuid(peer, "peer_environment_id"),
  };
}

export function readPeerList(value: unknown): PeerList {
  const list = readExact(value, "peers", ["environment_id", "peers"]);

  return {
    environment_id: readUuid(list, "environment_id"),
    peers: list.list("peers").map((item, index) => readPeer(item, `peers[${index}]`)),
  };
}

export function readPairClaim(value: unknown): PairClaim {
  return { code: readExact(value, "pair", ["code"]).str("code") };
}

export function readPairedDevice(value: unknown): PairedDevice {
  const device = readExact(value, "paired", ["environment_id", "device_id", "token"]);

  return {
    environment_id: readUuid(device, "environment_id"),
    device_id: device.str("device_id"),
    token: device.str("token"),
  };
}
