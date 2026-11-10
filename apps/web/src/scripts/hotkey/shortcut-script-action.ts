import type { Action } from "../../shortcuts/shortcut-actions.ts";

const PREFIX = "script.";

/* encoded: "#2" would read as a second slot */
export function scriptActionId(name: string): `script.${string}` {
  return `${PREFIX}${encodeURIComponent(name)}`;
}

/* null for any other action */
export function scriptNameOf(id: string): string | null {
  if (!id.startsWith(PREFIX)) {
    return null;
  }

  try {
    return decodeURIComponent(id.slice(PREFIX.length));
  } catch {
    return null;
  }
}

/* no default key; fires in any scope */
export function scriptAction(id: string): Action | undefined {
  const name = scriptNameOf(id);

  if (name === null || name === "") {
    return undefined;
  }

  return {
    id: scriptActionId(name),
    label: `Run ${name}`,
    group: "Scripts",
    scope: "global",
    hold: false,
    fallback: "",
  };
}
