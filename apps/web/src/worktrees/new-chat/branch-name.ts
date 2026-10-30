export const DEFAULT_PREFIX = "markhor/";

const BANNED_MARKS = " ~^:?*[\\";

function banned(character: string): boolean {
  const code = character.charCodeAt(0);

  return code <= 0x1f || code === 0x7f || BANNED_MARKS.includes(character);
}

function withoutBanned(text: string): string {
  return [...text].filter((character) => !banned(character)).join("");
}

/* mirrors the server's ref rules; it re-checks */
export function branchProblem(name: string): string | null {
  if (name === "") {
    return "A branch name can't be empty.";
  }

  if (name === "@" || /^[/.-]/.test(name) || /[/.]$/.test(name)) {
    return "A branch name can't start with / . or -, or end with / or .";
  }

  if (name.endsWith(".lock") || name.includes("..") || name.includes("//") || name.includes("@{")) {
    return "A branch name can't contain .. // @{ or end with .lock";
  }

  if ([...name].some(banned)) {
    return "A branch name can't contain spaces or ~ ^ : ? * [ \\";
  }

  const dotted = name.split("/").some((part) => part.startsWith(".") || part.endsWith(".lock"));

  return dotted ? "A branch name part can't start with . or end with .lock" : null;
}

function cleanSegment(part: string): string {
  return part.replace(/^\.+/, "").replace(/\.lock$/, "");
}

/* the closest valid name to what was typed */
export function sanitizeBranchName(raw: string): string {
  const dashed = withoutBanned(raw.trim().replace(/\s+/g, "-"));
  const parts = dashed
    .split("/")
    .map(cleanSegment)
    .filter((part) => part !== "");
  const joined = parts
    .join("/")
    .replace(/\.{2,}/g, ".")
    .replace(/@\{/g, "@");

  return joined.replace(/^[-.]+/, "").replace(/[/.]+$/, "");
}

/* only the prefix left means: let the server name it */
export function typedBranch(raw: string, prefix: string): string | null {
  const name = sanitizeBranchName(raw);

  return name === "" || name === sanitizeBranchName(prefix) ? null : name;
}
