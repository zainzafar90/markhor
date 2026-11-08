import { json, queryString, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/api-result.ts";
import {
  readAccountList,
  readAccountReply,
  readRemovedAccount,
  type AccountList,
  type AccountReply,
  type AddAccountRequest,
  type RemovedAccount,
  type RenameAccountRequest,
} from "../contract/agent/account-contract.ts";

export type AccountsApi = {
  listAccounts(refresh: boolean): Promise<ApiResult<AccountList>>;
  /* held until background sign-in checks finish */
  settleAccounts(): Promise<ApiResult<AccountList>>;
  addAccount(body: AddAccountRequest): Promise<ApiResult<AccountReply>>;
  renameAccount(accountId: string, body: RenameAccountRequest): Promise<ApiResult<AccountReply>>;
  removeAccount(accountId: string): Promise<ApiResult<RemovedAccount>>;
};

function accountPath(accountId: string): string {
  return `/v1/accounts/${encodeURIComponent(accountId)}`;
}

export function createHttpAccountsApi(call: HttpCall): AccountsApi {
  return {
    listAccounts: (refresh) => {
      const query = queryString({ refresh: refresh ? "true" : null });

      return call("GET", `/v1/accounts${query}`, json(readAccountList));
    },
    settleAccounts: () => call("GET", "/v1/accounts?settled=true", json(readAccountList)),
    addAccount: (body) => call("POST", "/v1/accounts", json(readAccountReply), body),
    renameAccount: (accountId, body) =>
      call("PUT", accountPath(accountId), json(readAccountReply), body),
    removeAccount: (accountId) =>
      call("POST", `${accountPath(accountId)}/remove`, json(readRemovedAccount), {}),
  };
}
