export type FetchRule = "pass" | "shell" | "cache_first" | "network_first";

export type FetchFacts = {
  method: string;
  url: string;
  mode: string;
  accept: string;
  authorized: boolean;
  origin: string;
};

/* every SPA route serves the same index.html */
export const SHELL_KEY = "/";

export const WARM_KIND = "markhor-offline-warm";

function isApi(path: string): boolean {
  return path === "/v1" || path.startsWith("/v1/");
}

/* never cache API, streams, auth or uploads */
export function fetchRule(facts: FetchFacts): FetchRule {
  const url = new URL(facts.url, facts.origin);

  if (facts.method !== "GET" || url.origin !== facts.origin || facts.authorized) {
    return "pass";
  }

  if (isApi(url.pathname) || facts.accept.includes("text/event-stream")) {
    return "pass";
  }

  if (url.pathname === "/push-worker.js") {
    return "pass";
  }

  if (facts.mode === "navigate") {
    return "shell";
  }

  return url.pathname.startsWith("/assets/") ? "cache_first" : "network_first";
}

/* null: not a warm message */
export function readWarmUrls(data: unknown, origin: string): string[] | null {
  if (typeof data !== "object" || data === null || Reflect.get(data, "kind") !== WARM_KIND) {
    return null;
  }

  const urls: unknown = Reflect.get(data, "urls");

  if (!Array.isArray(urls)) {
    return null;
  }

  return urls.filter(
    (url): url is string =>
      typeof url === "string" &&
      URL.canParse(url, origin) &&
      fetchRule({ method: "GET", url, mode: "cors", accept: "*/*", authorized: false, origin }) !==
        "pass",
  );
}
