import { readFileSync } from "node:fs";

import {
  readTransferView,
  type TransferState,
  type TransferView,
} from "../contract/transfer/transfer-contract.ts";
import {
  readTransferPreview,
  type TransferPreview,
} from "../contract/transfer/transfer-preview-contract.ts";

const FIXTURES = new URL("../../../../crates/contract/fixtures/", import.meta.url);

function fixture(name: string): unknown {
  return JSON.parse(readFileSync(new URL(name, FIXTURES), "utf8"));
}

/* the server's own examples, for tests of the view rules */
export function readyPreview(): TransferPreview {
  return readTransferPreview(fixture("reply-transfer-preview.json"));
}

export function refusedPreview(): TransferPreview {
  return readTransferPreview(fixture("reply-transfer-preview-refused.json"));
}

export function viewIn(state: TransferState, reason: string | null = null): TransferView {
  return { ...readTransferView(fixture("reply-transfer-view.json")), state, reason };
}
