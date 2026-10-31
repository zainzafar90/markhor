import { json, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/markhor-api.ts";
import {
  readTransferView,
  type PreviewTransferRequest,
  type StartTransferRequest,
  type TransferView,
} from "../contract/transfer/transfer-contract.ts";
import {
  readTransferPreview,
  type TransferPreview,
} from "../contract/transfer/transfer-preview-contract.ts";

/* peers answer dry runs slowly */
const PREVIEW_TIMEOUT_MS = 30_000;

/* hub routes: own server, never via a peer */
export type TransferApi = {
  previewMove(body: PreviewTransferRequest): Promise<ApiResult<TransferPreview>>;
  startMove(body: StartTransferRequest): Promise<ApiResult<TransferView>>;
  getMove(transferId: string): Promise<ApiResult<TransferView>>;
  resolveMove(transferId: string): Promise<ApiResult<TransferView>>;
  cancelMove(transferId: string): Promise<ApiResult<TransferView>>;
};

function transferPath(transferId: string, tail: string): string {
  return `/v1/transfers/${encodeURIComponent(transferId)}${tail}`;
}

export function createHttpTransferApi(call: HttpCall): TransferApi {
  return {
    previewMove: (body) =>
      call("POST", "/v1/transfers/preview", json(readTransferPreview), body, PREVIEW_TIMEOUT_MS),
    startMove: (body) => call("POST", "/v1/transfers", json(readTransferView), body),
    getMove: (transferId) => call("GET", transferPath(transferId, ""), json(readTransferView)),
    resolveMove: (transferId) =>
      call("POST", transferPath(transferId, "/resolve"), json(readTransferView), {}),
    cancelMove: (transferId) =>
      call("POST", transferPath(transferId, "/cancel"), json(readTransferView), {}),
  };
}
