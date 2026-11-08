const MAX_NAME_BYTES = 255;

/* null: may be sent */
export function nameProblem(name: string): string | null {
  if (name === "") {
    return "Enter a name.";
  }

  if (name.includes("/") || name.includes("\0")) {
    return "A name cannot contain a slash.";
  }

  if (name === "." || name === "..") {
    return "That name is not allowed.";
  }

  if (new TextEncoder().encode(name).length > MAX_NAME_BYTES) {
    return "That name is too long.";
  }

  return null;
}

/* "" is the chat folder itself */
export function folderOf(path: string): string {
  const cut = path.lastIndexOf("/");

  return cut === -1 ? "" : path.slice(0, cut);
}

export function joinPath(folder: string, name: string): string {
  return folder === "" ? name : `${folder}/${name}`;
}

export function baseName(path: string): string {
  return path.slice(path.lastIndexOf("/") + 1);
}
