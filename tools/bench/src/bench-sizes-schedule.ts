/* S42: idle seconds, watched seconds, run rounds */
export type ScheduleSizes = { idleSeconds: number; watchSeconds: number; rounds: number };

export const SCHEDULE_FULL: ScheduleSizes = { idleSeconds: 60, watchSeconds: 600, rounds: 20 };

export const SCHEDULE_QUICK: ScheduleSizes = { idleSeconds: 5, watchSeconds: 65, rounds: 4 };
