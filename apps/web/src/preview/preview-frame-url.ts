import { FIRST_PORT } from "./preview-address.ts";

export type PageOrigin = { protocol: string; hostname: string; port: string };

export type FrameUrl = { kind: "ok"; url: string } | { kind: "refused"; reason: string };

const ENTER = /^\/__zenro\/enter\?ticket=[0-9a-f]{32}$/;

function refused(reason: string): FrameUrl {
  return { kind: "refused", reason };
}

function samePort(page: PageOrigin, gatewayPort: number): boolean {
  const own = page.port === "" ? 80 : Number(page.port);

  return own === gatewayPort;
}

/* a preview always loads from its own port, never from the page that holds the token */
export function previewFrameUrl(
  page: PageOrigin,
  ticket: { gateway_port: number; enter_path: string },
): FrameUrl {
  if (page.protocol !== "http:") {
    return refused("Previews need Zenro on plain http, which this page is not.");
  }

  const port = ticket.gateway_port;

  if (!Number.isInteger(port) || port < FIRST_PORT || port > 65535 || samePort(page, port)) {
    return refused("The server named a preview port this page will not open.");
  }

  if (!ENTER.test(ticket.enter_path)) {
    return refused("The server sent a sign-in path this page does not recognise.");
  }

  return { kind: "ok", url: `http://${page.hostname}:${ticket.gateway_port}${ticket.enter_path}` };
}
