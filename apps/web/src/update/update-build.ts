import { DRAFT_PREFIX } from "../composer/composer-draft.ts";

export type BuildAction = "none" | "notice" | "reload";

const BUILD_META = /<meta\s+name="markhor-build"\s+content="([^"]*)"/;

export function parseBuild(html: string): string | null {
  return BUILD_META.exec(html)?.[1] ?? null;
}

/* an unstamped dev page never differs */
function differs(loaded: string | null, served: string | null): boolean {
  return loaded !== null && served !== null && loaded !== served && !loaded.startsWith("__");
}

export function buildAction(input: {
  loaded: string | null;
  served: string | null;
  typing: boolean;
  running: boolean;
}): BuildAction {
  if (!differs(input.loaded, input.served)) {
    return "none";
  }

  return input.typing || input.running ? "notice" : "reload";
}

export function hasTypedDraft(store: Pick<Storage, "length" | "key" | "getItem">): boolean {
  for (let at = 0; at < store.length; at += 1) {
    const key = store.key(at);

    if (key?.startsWith(DRAFT_PREFIX) && (store.getItem(key) ?? "") !== "") {
      return true;
    }
  }

  return false;
}
