/* S42: idle seconds with nothing enabled; seconds watched with a task enabled; run rounds over 50 tasks */
export type ScheduleSizes = { idleSeconds: number; watchSeconds: number; rounds: number };

export const SCHEDULE_FULL: ScheduleSizes = { idleSeconds: 60, watchSeconds: 600, rounds: 20 };

export const SCHEDULE_QUICK: ScheduleSizes = { idleSeconds: 5, watchSeconds: 65, rounds: 4 };
