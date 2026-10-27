/* climbs with ".." from the folder; null when it leaves the root */
export function fromFolder(folder: string, name: string): string | null {
  const parts = folder.split("/");

  for (const part of name.split("/")) {
    if (part !== "..") {
      parts.push(part);
    } else if (parts.pop() === undefined) {
      return null;
    }
  }

  return parts.join("/");
}
