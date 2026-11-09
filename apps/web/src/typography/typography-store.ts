import { createDeviceStore, readKey, writeKey } from "../settings/device-setting-store.ts";
import { deviceStorage, type SettingStorage } from "../settings/device-storage.ts";
import { parseFamilies } from "../terminal/terminal-font-family.ts";
import {
  clampSize,
  fontStack,
  parseChatWidth,
  parseSize,
  parseSmoothing,
  SIZE_SPECS,
  type ChatWidth,
  type SizeKind,
  type Smoothing,
} from "./typography-values.ts";

export type FamilyKind = "ui" | "code" | "composer";

export type Typography = {
  families: Record<FamilyKind, string>;
  sizes: Record<SizeKind, number | null>;
  smoothing: Smoothing;
  width: ChatWidth;
};

const FAMILY_KEY: Record<FamilyKind, string> = {
  ui: "markhor.font.ui",
  code: "markhor.font.code",
  composer: "markhor.font.composer",
};
const SIZE_KEY: Record<SizeKind, string> = {
  ui: "markhor.size.ui",
  prompt: "markhor.size.prompt",
  code: "markhor.size.code",
};
const SMOOTHING_KEY = "markhor.smoothing";
const WIDTH_KEY = "markhor.chat-width";

export function readTypography(storage: SettingStorage | null): Typography {
  const family = (kind: FamilyKind): string =>
    parseFamilies(readKey(storage, FAMILY_KEY[kind]) ?? "").join(", ");
  const size = (kind: SizeKind): number | null => parseSize(kind, readKey(storage, SIZE_KEY[kind]));

  return {
    families: { ui: family("ui"), code: family("code"), composer: family("composer") },
    sizes: { ui: size("ui"), prompt: size("prompt"), code: size("code") },
    smoothing: parseSmoothing(readKey(storage, SMOOTHING_KEY)),
    width: parseChatWidth(readKey(storage, WIDTH_KEY)),
  };
}

export type RootVars = {
  properties: Record<string, string | null>;
  attributes: Record<string, string | null>;
};

/* the boot script in index.html mirrors this */
export function rootVars(typography: Typography): RootVars {
  const { families, sizes } = typography;

  return {
    properties: {
      "--font-sans-user": fontStack(families.ui),
      "--font-mono-user": fontStack(families.code),
      "--font-composer-user": fontStack(families.composer),
      "--ui-scale": sizes.ui === null ? null : String(sizes.ui / SIZE_SPECS.ui.fallback),
      "--prompt-size": sizes.prompt === null ? null : `${sizes.prompt}px`,
      "--code-size": sizes.code === null ? null : `${sizes.code}px`,
    },
    attributes: {
      "data-smoothing": typography.smoothing === "auto" ? "auto" : null,
      "data-chat-width": typography.width === "comfortable" ? null : typography.width,
    },
  };
}

type Root = Pick<HTMLElement, "style" | "setAttribute" | "removeAttribute">;

export function applyRootVars(root: Root, vars: RootVars): void {
  for (const [name, value] of Object.entries(vars.properties)) {
    if (value === null) {
      root.style.removeProperty(name);
    } else {
      root.style.setProperty(name, value);
    }
  }

  for (const [name, value] of Object.entries(vars.attributes)) {
    if (value === null) {
      root.removeAttribute(name);
    } else {
      root.setAttribute(name, value);
    }
  }
}

export const typographyStore = createDeviceStore(() => readTypography(deviceStorage()));

let following = false;

export function applySavedTypography(): void {
  if (!following) {
    following = true;
    typographyStore.subscribe(() =>
      applyRootVars(document.documentElement, rootVars(typographyStore.get())),
    );
  }

  applyRootVars(document.documentElement, rootVars(typographyStore.get()));
}

/* false: this browser would not save it */
function save(key: string, value: string | null): boolean {
  const saved = writeKey(deviceStorage(), key, value);

  typographyStore.refresh();

  return saved;
}

export function saveFontFamily(kind: FamilyKind, input: string): boolean {
  const value = parseFamilies(input).join(", ");

  return save(FAMILY_KEY[kind], value === "" ? null : value);
}

/* null resets to the default */
export function saveFontSize(kind: SizeKind, size: number | null): boolean {
  return save(SIZE_KEY[kind], size === null ? null : String(clampSize(kind, size)));
}

export function saveSmoothing(value: Smoothing): boolean {
  return save(SMOOTHING_KEY, value === "antialiased" ? null : value);
}

export function saveChatWidth(value: ChatWidth): boolean {
  return save(WIDTH_KEY, value === "comfortable" ? null : value);
}
