/* the agents the dock has a socket for, in socket order */
export const DOCK_AGENTS = ["claude", "codex", "opencode", "pi"] as const;

export type DockAgent = (typeof DOCK_AGENTS)[number];

/* 16 by 16 marks; Claude keeps its brand colour */
export const AGENT_MARK: Record<DockAgent, string> = {
  claude: `<path d="M8 1.5v13M1.5 8h13M3.4 3.4l9.2 9.2M12.6 3.4l-9.2 9.2" fill="none" stroke="#d97757" stroke-width="1.8" stroke-linecap="round"/>`,
  codex: `<path d="M8 1.5 13.6 4.75v6.5L8 14.5 2.4 11.25v-6.5z" fill="none" stroke="var(--anatomy-hi)" stroke-width="1.4" stroke-linejoin="round"/><path d="M6 6.5 7.5 8 6 9.5M8.5 9.8H10.5" fill="none" stroke="var(--anatomy-hi)" stroke-width="1.4" stroke-linecap="round"/>`,
  opencode: `<path d="M5.5 2.5h-2v11h2M10.5 2.5h2v11h-2" fill="none" stroke="var(--anatomy-mid)" stroke-width="1.6" stroke-linecap="round"/>`,
  pi: `<text x="8" y="12.4" text-anchor="middle" font-family="IBM Plex Mono, monospace" font-size="13" fill="var(--anatomy-hi)">π</text>`,
};
