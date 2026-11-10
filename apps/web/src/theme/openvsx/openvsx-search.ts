import { fetchCapped, isTrustedUrl } from "./openvsx-fetch.ts";
import { OpenVsxError } from "./openvsx-error.ts";
import {
  MAX_QUERY_LENGTH,
  MAX_RESULTS,
  MAX_SEARCH_BYTES,
  SEARCH_URL,
  SMALL_TIMEOUT_MS,
} from "./openvsx-limits.ts";

export type OpenVsxExtension = {
  id: string;
  name: string;
  publisher: string;
  downloads: number;
  vsixUrl: string;
  sha256Url: string;
};

function isJson(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function text(value: unknown, max: number): string {
  return typeof value === "string" ? value.trim().slice(0, max) : "";
}

function toExtension(value: unknown): OpenVsxExtension | null {
  if (!isJson(value) || !isJson(value.files)) {
    return null;
  }

  const publisher = text(value.namespace, 80);
  const slug = text(value.name, 80);
  const { download, sha256 } = value.files;

  if (publisher === "" || slug === "" || !isTrustedUrl(download) || !isTrustedUrl(sha256)) {
    return null;
  }

  const count = value.downloadCount;

  return {
    id: `${publisher}.${slug}`,
    name: text(value.displayName, 80) || slug,
    publisher,
    downloads: typeof count === "number" && Number.isFinite(count) ? count : 0,
    vsixUrl: download,
    sha256Url: sha256,
  };
}

export function parseSearch(bytes: Uint8Array): OpenVsxExtension[] {
  let value: unknown;

  try {
    value = JSON.parse(new TextDecoder().decode(bytes));
  } catch {
    throw new OpenVsxError("open-vsx.org sent an answer this app cannot read.");
  }

  if (!isJson(value) || !Array.isArray(value.extensions)) {
    throw new OpenVsxError("open-vsx.org sent an answer this app cannot read.");
  }

  return value.extensions
    .map(toExtension)
    .filter((each) => each !== null)
    .slice(0, MAX_RESULTS);
}

export async function searchThemes(
  query: string,
  signal?: AbortSignal,
): Promise<OpenVsxExtension[]> {
  const term = query.trim().slice(0, MAX_QUERY_LENGTH);

  if (term === "") {
    return [];
  }

  const url = new URL(SEARCH_URL);

  url.searchParams.set("query", term);
  url.searchParams.set("category", "Themes");
  url.searchParams.set("sortBy", "downloadCount");
  url.searchParams.set("sortOrder", "desc");
  url.searchParams.set("size", String(MAX_RESULTS));

  return parseSearch(await fetchCapped(url.toString(), MAX_SEARCH_BYTES, SMALL_TIMEOUT_MS, signal));
}
