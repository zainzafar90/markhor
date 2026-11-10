import { readExact, readUuid } from "../../contract/contract-reader.ts";

export const ICON_EMOJI_MAX_CHARS = 8;

export type IconChoice = { kind: "emoji"; emoji: string } | { kind: "file"; path: string };

export type ProjectIconChoice = { project_id: string; icon: IconChoice };

export type ProjectIconChoices = { environment_id: string; icons: ProjectIconChoice[] };

/* null icon clears the choice */
export type SetProjectIcon = { icon: IconChoice | null };

function readIconChoice(value: unknown): IconChoice {
  const kind = readExact(value, "icon", ["kind"]).oneOf("kind", ["emoji", "file"] as const);

  if (kind === "emoji") {
    return { kind, emoji: readExact(value, "icon", ["emoji"]).str("emoji") };
  }

  return { kind, path: readExact(value, "icon", ["path"]).str("path") };
}

export function readProjectIconChoices(value: unknown): ProjectIconChoices {
  const reply = readExact(value, "project_icons", ["environment_id", "icons"]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    icons: reply.list("icons").map((entry) => {
      const row = readExact(entry, "project_icon", ["project_id", "icon"]);

      return { project_id: readUuid(row, "project_id"), icon: readIconChoice(row.raw("icon")) };
    }),
  };
}

export function readSetProjectIcon(value: unknown): SetProjectIcon {
  const body = readExact(value, "set_project_icon", ["icon"]);
  const icon = body.raw("icon");

  return { icon: icon === null || icon === undefined ? null : readIconChoice(icon) };
}
