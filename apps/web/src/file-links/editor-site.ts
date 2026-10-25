const PEER_PATH = "/v1/peers/";

function parsed(envKey: string): URL | null {
  return URL.canParse(envKey) ? new URL(envKey) : null;
}

/* a hub peer is another machine behind this origin */
function isPeer(url: URL): boolean {
  return url.pathname.startsWith(PEER_PATH);
}

function isLoopback(hostname: string): boolean {
  return (
    hostname === "localhost" ||
    hostname === "127.0.0.1" ||
    hostname === "[::1]" ||
    hostname.endsWith(".localhost")
  );
}

/* local: the server runs on this device */
export function isLocalEnvironment(envKey: string): boolean {
  const url = parsed(envKey);

  return url !== null && !isPeer(url) && isLoopback(url.hostname);
}

/* the pair url's host, offered until the user types one */
export function suggestedSshHost(envKey: string): string {
  const url = parsed(envKey);

  return url === null || isPeer(url) || isLoopback(url.hostname) ? "" : url.hostname;
}
