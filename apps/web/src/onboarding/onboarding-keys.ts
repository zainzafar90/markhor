export type TargetFacts = {
  tag: string;
  editable: boolean;
  insideDialog: boolean;
  /* chosen option: Enter starts */
  chosen: boolean;
};

export type KeyFacts = {
  key: string;
  target: TargetFacts;
  defaultPrevented: boolean;
};

export type KeyAction = "start" | "none";

const OWN_ENTER = ["button", "a", "summary"];

export function keyAction(facts: KeyFacts): KeyAction {
  const { target } = facts;

  if (facts.defaultPrevented || facts.key !== "Enter") {
    return "none";
  }

  if (target.chosen && !target.insideDialog) {
    return "start";
  }

  const owned = target.editable || OWN_ENTER.includes(target.tag);

  return owned || target.insideDialog ? "none" : "start";
}

const TEXT_TAGS = ["input", "textarea", "select"];

export function targetFacts(target: EventTarget | null): TargetFacts {
  if (!(target instanceof HTMLElement)) {
    return { tag: "", editable: false, insideDialog: false, chosen: false };
  }

  const tag = target.tagName.toLowerCase();

  return {
    tag,
    editable: target.isContentEditable || TEXT_TAGS.includes(tag),
    insideDialog: target.closest("dialog:not(.onboarding)") !== null,
    chosen: target.getAttribute("data-chosen") === "true",
  };
}
