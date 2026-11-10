import { importVsCodeTheme, type ImportResult } from "../theme-vscode.ts";
import type { Theme } from "../theme-roles.ts";
import { sha256 } from "../../retry-edit/resend-sha256.ts";
import { OpenVsxError } from "./openvsx-error.ts";
import { fetchCapped } from "./openvsx-fetch.ts";
import { MAX_VSIX_BYTES, SMALL_TIMEOUT_MS, VSIX_TIMEOUT_MS } from "./openvsx-limits.ts";
import type { OpenVsxExtension } from "./openvsx-search.ts";
import { unzipJsonFiles } from "./openvsx-unzip.ts";
import { themesFromFiles } from "./openvsx-vsix.ts";

export type FoundTheme = { label: string; result: ImportResult };

export async function sha256Hex(bytes: Uint8Array): Promise<string> {
  const digest =
    globalThis.crypto?.subtle === undefined
      ? sha256(bytes)
      : new Uint8Array(await crypto.subtle.digest("SHA-256", bytes.slice()));

  return [...digest].map((byte) => byte.toString(16).padStart(2, "0")).join("");
}

export function parseChecksum(bytes: Uint8Array): string {
  const first = new TextDecoder().decode(bytes).trim().split(/\s+/)[0] ?? "";

  if (!/^[a-f0-9]{64}$/i.test(first)) {
    throw new OpenVsxError("open-vsx.org sent an unreadable checksum.");
  }

  return first.toLowerCase();
}

export function mapThemes(
  files: ReadonlyMap<string, string>,
  candidates: readonly Theme[],
): FoundTheme[] {
  return themesFromFiles(files).map(({ label, source }) => ({
    label,
    result: importVsCodeTheme(source, null, candidates),
  }));
}

export async function installExtension(
  extension: OpenVsxExtension,
  candidates: readonly Theme[],
  signal?: AbortSignal,
): Promise<FoundTheme[]> {
  const [vsix, checksum] = await Promise.all([
    fetchCapped(extension.vsixUrl, MAX_VSIX_BYTES, VSIX_TIMEOUT_MS, signal),
    fetchCapped(extension.sha256Url, 256, SMALL_TIMEOUT_MS, signal),
  ]);

  if ((await sha256Hex(vsix)) !== parseChecksum(checksum)) {
    throw new OpenVsxError("The download did not match its checksum. Nothing was kept.");
  }

  return mapThemes(await unzipJsonFiles(vsix), candidates);
}
