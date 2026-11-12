/// <reference types="vite/client" />

/* set from package.json by vite.config.ts */
declare const MARKHOR_VERSION: string;

/* worker cache id, stamped per build by vite.config.ts */
declare const MARKHOR_BUILD: string;

/* worker install list, stamped per build by vite.config.ts */
declare const MARKHOR_PRECACHE: readonly string[];
