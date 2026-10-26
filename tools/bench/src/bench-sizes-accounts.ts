/* S52: accounts listed, cold refreshes, cached reads, idle seconds */
export type AccountsSizes = {
  accounts: number;
  coldOpens: number;
  cachedReads: number;
  idleSeconds: number;
};

export const ACCOUNTS_FULL: AccountsSizes = {
  accounts: 6,
  coldOpens: 10,
  cachedReads: 100,
  idleSeconds: 10,
};

export const ACCOUNTS_QUICK: AccountsSizes = {
  ...ACCOUNTS_FULL,
  coldOpens: 4,
  cachedReads: 40,
  idleSeconds: 4,
};

export function accountsSizes(quick: boolean): AccountsSizes {
  return quick ? ACCOUNTS_QUICK : ACCOUNTS_FULL;
}
