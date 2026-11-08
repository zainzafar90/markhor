export type Address =
  | { kind: "local"; port: number | null; path: string }
  | { kind: "external"; url: string }
  | { kind: "invalid"; reason: string };

export const FIRST_PORT = 1024;
const LAST_PORT = 65535;
const LOOPBACK_HOSTS = new Set(["localhost", "127.0.0.1", "[::1]", "0.0.0.0"]);
const PORT_FIRST = /^:?(\d{1,6})([/?#].*)?$/;
const SCHEME = /^[a-z][a-z\d+.-]*:\/\//i;
const OTHER_SCHEME = /^[a-z][a-z\d+.-]*:(?!\d+(?:[/?#]|$))/i;
const ANSI = new RegExp(`${String.fromCharCode(27)}\\[[0-9;]*m`, "g");
const LOOPBACK_URL =
  /https?:\/\/(?:localhost|127\.0\.0\.1|\[::1\]|0\.0\.0\.0):(\d{2,5})(\/[^\s"'<>)\]]*)?/;

function invalid(reason: string): Address {
  return { kind: "invalid", reason };
}

function localAt(port: number, path: string): Address {
  if (!Number.isInteger(port) || port < 1 || port > LAST_PORT) {
    return invalid("Ports run from 1 to 65535.");
  }

  if (port < FIRST_PORT) {
    return invalid("Ports below 1024 are not previewed.");
  }

  return { kind: "local", port, path: path === "" ? "/" : path };
}

function defaultPort(url: URL): number {
  if (url.port !== "") {
    return Number(url.port);
  }

  return url.protocol === "https:" ? 443 : 80;
}

function fromUrl(text: string): Address {
  const loopback = /^(?:localhost|127\.0\.0\.1|0\.0\.0\.0|\[::1?\])(?::|\/|$)/i.test(text);
  const candidate = SCHEME.test(text) ? text : `${loopback ? "http" : "https"}://${text}`;
  let url: URL;

  try {
    url = new URL(candidate);
  } catch {
    return invalid("That is not a port, path or address.");
  }

  if (url.protocol !== "http:" && url.protocol !== "https:") {
    return invalid("Only http and https addresses open.");
  }

  if (url.username !== "" || url.password !== "") {
    return invalid("Addresses with a user name or password do not open.");
  }

  if (isLoopbackHost(url.hostname)) {
    return localAt(defaultPort(url), `${url.pathname}${url.search}${url.hash}`);
  }

  const dotted = url.hostname.includes(".") || url.hostname.startsWith("[");

  if (dotted || SCHEME.test(text)) {
    return { kind: "external", url: url.href };
  }

  return invalid("That is not a port, path or address.");
}

export function parseAddress(input: string): Address {
  const text = input.trim();

  if (text === "") {
    return invalid("Type a port, a path or an address.");
  }

  if (/\s/.test(text)) {
    return invalid("An address has no spaces.");
  }

  if (text.startsWith("/")) {
    return text.startsWith("//")
      ? invalid("A path starts with a single slash.")
      : { kind: "local", port: null, path: text };
  }

  const portFirst = PORT_FIRST.exec(text);

  if (portFirst) {
    return localAt(Number(portFirst[1]), portFirst[2] ?? "/");
  }

  if (OTHER_SCHEME.test(text) && !SCHEME.test(text)) {
    return invalid("Only http and https addresses open.");
  }

  return fromUrl(text);
}

export function isLoopbackHost(hostname: string): boolean {
  return LOOPBACK_HOSTS.has(hostname);
}

export function previewTarget(href: string): string | null {
  if (!/^https?:\/\//i.test(href)) {
    return null;
  }

  const address = parseAddress(href);

  return address.kind === "local" && address.port !== null
    ? `${address.port}${address.path}`
    : null;
}

export function findLoopbackUrl(output: string): { port: number; path: string } | null {
  const match = LOOPBACK_URL.exec(output.replace(ANSI, ""));

  if (!match) {
    return null;
  }

  const port = Number(match[1]);

  return port >= FIRST_PORT && port <= LAST_PORT ? { port, path: match[2] ?? "/" } : null;
}
