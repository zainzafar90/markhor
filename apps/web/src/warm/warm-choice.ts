import {
  WARM_CAPS,
  type WarmCap,
  type WarmChatsSettings,
} from "../contract/conversation/warm-chats-contract.ts";

/* one select covers on/off and the cap */
export type WarmChoice = "off" | WarmCap;

export const WARM_CHOICES: readonly WarmChoice[] = ["off", ...WARM_CAPS];

export const WARM_CHOICE_LABEL: Record<WarmChoice, string> = {
  off: "Off",
  two: "Up to 2 chats",
  five: "Up to 5 chats",
  unlimited: "No limit",
};

export function warmChoice(settings: WarmChatsSettings): WarmChoice {
  return settings.enabled ? settings.cap : "off";
}

/* off keeps the cap for next time */
export function settingsFor(choice: WarmChoice, current: WarmChatsSettings): WarmChatsSettings {
  if (choice === "off") {
    return { enabled: false, cap: current.cap };
  }

  return { enabled: true, cap: choice };
}

export function asWarmChoice(value: string): WarmChoice | null {
  return WARM_CHOICES.find((choice) => choice === value) ?? null;
}
