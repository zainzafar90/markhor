/* S42: idle seconds with nothing enabled; seconds watched with a task enabled */
export type ScheduleSizes = { idleSeconds: number; watchSeconds: number };

export const SCHEDULE_FULL: ScheduleSizes = { idleSeconds: 60, watchSeconds: 600 };

export const SCHEDULE_QUICK: ScheduleSizes = { idleSeconds: 5, watchSeconds: 65 };
