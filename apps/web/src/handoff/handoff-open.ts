export const AGENT_MENU_ID = "composer-agent-picker";

export function openAgentPicker(): void {
  setTimeout(() => document.getElementById(AGENT_MENU_ID)?.click(), 0);
}
