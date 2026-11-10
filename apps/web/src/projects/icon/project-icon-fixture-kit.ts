import { readProjectIconChoices, readSetProjectIcon } from "./project-icon-contract.ts";

export const PROJECT_ICON_READERS: Record<string, (value: unknown) => unknown> = {
  "project-icon-choices.json": readProjectIconChoices,
  "project-icon-set.json": readSetProjectIcon,
};
