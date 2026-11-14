import type { ChatSetting } from "../models/use-chat-setting.ts";
import { planToggleValue } from "./agent-controls.ts";

export type PlanToggle = { on: boolean; busy: boolean; toggle(): void };

export function planToggle(plan: ChatSetting): PlanToggle {
  return {
    on: plan.shown === "on",
    busy: plan.change.kind === "saving",
    toggle: () => plan.choose(planToggleValue(plan.shown)),
  };
}
