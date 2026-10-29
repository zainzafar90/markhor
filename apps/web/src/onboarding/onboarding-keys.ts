import type { StepId } from "./onboarding-steps.ts";

export type TargetFacts = {
  tag: string;
  editable: boolean;
  insideTerminal: boolean;
  insideDialog: boolean;
  /* an option already chosen: Enter keeps it and moves on */
  chosen: boolean;
};

export type KeyFacts = {
  key: string;
  step: StepId;
  target: TargetFacts;
  defaultPrevented: boolean;
};

export type KeyAction = "primary" | "back" | "none";

const OWN_ENTER = ["button", "a", "summary"];

export function keyAction(facts: KeyFacts): KeyAction {
  const { target, step } = facts;

  if (facts.defaultPrevented) {
    return "none";
  }

  if (facts.key === "Enter") {
    const owned = target.editable || OWN_ENTER.includes(target.tag);

    if (target.chosen && !target.insideDialog) {
      return "primary";
    }

    return owned || target.insideDialog ? "none" : "primary";
  }

  if (facts.key !== "Escape") {
    return "none";
  }

  const ends = step === "welcome" || step === "done";

  const owned = target.editable || target.insideTerminal || target.insideDialog;

  return ends || owned ? "none" : "back";
}

const TEXT_TAGS = ["input", "textarea", "select"];

export function targetFacts(target: EventTarget | null): TargetFacts {
  if (!(target instanceof HTMLElement)) {
    return { tag: "", editable: false, insideTerminal: false, insideDialog: false, chosen: false };
  }

  const tag = target.tagName.toLowerCase();

  return {
    tag,
    editable: target.isContentEditable || TEXT_TAGS.includes(tag),
    insideTerminal: target.closest(".xterm, .terminal-pane") !== null,
    insideDialog: target.closest("dialog:not(.onboarding)") !== null,
    chosen: target.getAttribute("data-chosen") === "true",
  };
}
