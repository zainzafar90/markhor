import { readExact, readNullableUuid, readUuid } from "../contract-reader.ts";

const PEER_STATUSES = ["online", "offline", "rejected"] as const;

type PeerStatus = (typeof PEER_STATUSES)[number];

/* a machine the hub forwards to */
type PeerInfo = {
  peer_id: string;
  status: PeerStatus;
  peer_environment_id: string | null;
};

type PeerList = { environment_id: string; peers: PeerInfo[] };

type PairClaim = { code: string };

/* token shown once; server keeps only a hash */
type PairedDevice = { environment_id: string; device_id: string; token: string };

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
