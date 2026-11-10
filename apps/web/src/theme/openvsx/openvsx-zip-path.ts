import { OpenVsxError } from "./openvsx-error.ts";
import { MAX_ENTRY_NAME } from "./openvsx-limits.ts";

const ROOT = "extension";

function unsafe(): OpenVsxError {
  return new OpenVsxError("That theme package has an unsafe file path.");
}

function assertPlain(path: string): void {
  if (
    path === "" ||
    path.length > MAX_ENTRY_NAME ||
    path.includes("\0") ||
    path.includes("\\") ||
    path.startsWith("/") ||
    /^[a-zA-Z]:/.test(path)
  ) {
    throw unsafe();
  }
}

export function assertSafeEntry(name: string): void {
  assertPlain(name);

  if (name.split("/").includes("..")) {
    throw unsafe();
  }
}

export function resolvePackagePath(path: string, fromFile = `${ROOT}/package.json`): string {
  assertPlain(path);

  const segments = fromFile.split("/").slice(0, -1);

  for (const part of path.split("/")) {
    if (part === "" || part === ".") {
      continue;
    }

    if (part !== "..") {
      segments.push(part);
    } else if (segments.length > 1) {
      segments.pop();
    } else {
      throw unsafe();
    }
  }

  if (segments[0] !== ROOT || segments.length < 2) {
    throw unsafe();
  }

  return segments.join("/");
}
