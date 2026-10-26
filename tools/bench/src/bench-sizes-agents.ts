/* S45: forced page opens, cached reads, idle seconds, ticks of the fake updater */
export type AgentsSizes = {
  coldOpens: number;
  cachedReads: number;
  idleSeconds: number;
  updateTicks: number;
};

export const AGENTS_FULL: AgentsSizes = {
  coldOpens: 15,
  cachedReads: 50,
  idleSeconds: 10,
  updateTicks: 20,
};

export const AGENTS_QUICK: AgentsSizes = {
  coldOpens: 5,
  cachedReads: 20,
  idleSeconds: 4,
  updateTicks: 12,
};

export function agentsSizes(quick: boolean): AgentsSizes {
  return quick ? AGENTS_QUICK : AGENTS_FULL;
}
