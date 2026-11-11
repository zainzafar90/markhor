export const SEARCH_ENGINES = ["duckduckgo", "google", "bing", "brave", "kagi", "off"] as const;

export type SearchEngine = (typeof SEARCH_ENGINES)[number];

export const DEFAULT_SEARCH_ENGINE: SearchEngine = "duckduckgo";

export const SEARCH_ENGINE_LABELS: Record<SearchEngine, string> = {
  duckduckgo: "DuckDuckGo",
  google: "Google",
  bing: "Bing",
  brave: "Brave",
  kagi: "Kagi",
  off: "Off",
};

const TEMPLATES: Record<Exclude<SearchEngine, "off">, string> = {
  duckduckgo: "https://duckduckgo.com/?q=",
  google: "https://www.google.com/search?q=",
  bing: "https://www.bing.com/search?q=",
  brave: "https://search.brave.com/search?q=",
  kagi: "https://kagi.com/search?q=",
};

export function parseSearchEngine(value: string | null): SearchEngine {
  return SEARCH_ENGINES.find((engine) => engine === value) ?? DEFAULT_SEARCH_ENGINE;
}

export function searchUrl(engine: SearchEngine, query: string): string | null {
  return engine === "off" ? null : `${TEMPLATES[engine]}${encodeURIComponent(query)}`;
}
