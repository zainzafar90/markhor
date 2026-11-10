import { parseJsonc } from "../theme-jsonc.ts";
import { OpenVsxError } from "./openvsx-error.ts";
import { MAX_INCLUDE_DEPTH, MAX_THEMES_PER_PACKAGE } from "./openvsx-limits.ts";
import { resolvePackagePath } from "./openvsx-zip-path.ts";

type Json = Record<string, unknown>;
type Files = ReadonlyMap<string, string>;

export type VsixTheme = { label: string; source: string };

function isJson(value: unknown): value is Json {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function readJson(files: Files, path: string): Json {
  const text = files.get(path);

  if (text === undefined) {
    throw new OpenVsxError("A theme file is missing from that package.");
  }

  const parsed = parseJsonc(text.replace(/^﻿/, ""));

  if (parsed.kind === "invalid" || !isJson(parsed.value)) {
    throw new OpenVsxError("A theme file in that package is not valid JSON.");
  }

  return parsed.value;
}

function listOf(value: unknown): unknown[] {
  return Array.isArray(value) ? value : [];
}

function mergeOver(base: Json, top: Json): Json {
  return {
    ...base,
    ...top,
    colors: {
      ...(isJson(base.colors) ? base.colors : {}),
      ...(isJson(top.colors) ? top.colors : {}),
    },
    tokenColors: [...listOf(base.tokenColors), ...listOf(top.tokenColors)],
    semanticTokenColors: {
      ...(isJson(base.semanticTokenColors) ? base.semanticTokenColors : {}),
      ...(isJson(top.semanticTokenColors) ? top.semanticTokenColors : {}),
    },
  };
}

function loadTheme(files: Files, path: string, seen: readonly string[]): Json {
  if (seen.includes(path)) {
    throw new OpenVsxError("A theme in that package includes itself.");
  }

  if (seen.length >= MAX_INCLUDE_DEPTH) {
    throw new OpenVsxError("A theme in that package includes too many files.");
  }

  const theme = readJson(files, path);

  if (typeof theme.include !== "string") {
    return theme;
  }

  const base = loadTheme(files, resolvePackagePath(theme.include, path), [...seen, path]);

  return mergeOver(base, theme);
}

const UI_TYPE: Record<string, string> = {
  vs: "light",
  "vs-dark": "dark",
  "hc-light": "hc-light",
  "hc-black": "hc-black",
};

function labelOf(contribution: Json, fallback: string): string {
  const label = typeof contribution.label === "string" ? contribution.label.trim() : "";

  return label === "" ? fallback : label.slice(0, 60);
}

function contributions(files: Files): Json[] {
  const manifest = readJson(files, "extension/package.json");
  const contributes = isJson(manifest.contributes) ? manifest.contributes : {};
  const themes = listOf(contributes.themes).filter(isJson);

  if (themes.length === 0) {
    throw new OpenVsxError("That extension has no colour themes.");
  }

  if (themes.length > MAX_THEMES_PER_PACKAGE) {
    throw new OpenVsxError("That extension has too many themes to import safely.");
  }

  return themes;
}

export function themesFromFiles(files: Files): VsixTheme[] {
  const found: VsixTheme[] = [];

  for (const contribution of contributions(files)) {
    if (typeof contribution.path !== "string") {
      continue;
    }

    try {
      const path = resolvePackagePath(contribution.path);
      const uiTheme = typeof contribution.uiTheme === "string" ? contribution.uiTheme : "";
      const label = labelOf(contribution, path.split("/").at(-1) ?? "Theme");
      const theme = loadTheme(files, path, []);
      const type = UI_TYPE[uiTheme];

      found.push({
        label,
        source: JSON.stringify({ ...theme, name: label, ...(type ? { type } : {}) }),
      });
    } catch (error) {
      if (!(error instanceof OpenVsxError)) {
        throw error;
      }

      console.warn("openvsx: skipped a theme:", error.message);
    }
  }

  if (found.length === 0) {
    throw new OpenVsxError("None of that extension's themes could be read.");
  }

  return found;
}
