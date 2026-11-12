export type FetchRule = "pass" | "shell" | "cache_first";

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

  /* a miss in this build's cache goes to network */
  return facts.mode === "navigate" ? "shell" : "cache_first";
}
