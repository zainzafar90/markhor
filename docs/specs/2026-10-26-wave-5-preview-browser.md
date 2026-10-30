# Wave 5: Preview browser

2026-10-26. Behaviour spec. Sources: T3 Code @e9d61252, Zeron @4443e6b, Markhor main @17d6416.

## Goal
See the dev server a chat started, in a pane beside the chat, on the Mac and on the phone, even when the server
runs on the VPS and listens only on localhost. Markhor forwards to that one port through a private, separate-origin
gateway with its own sign-in. It never becomes a general proxy, and preview pages can never reach Markhor's token.

## Behaviours

B1 (Must). Find dev servers: loopback TCP listeners whose process carries this chat's `MARKHOR_ORIGIN` marker (set on
script runs, terminals and agent spawns, inherited by children). Unmarked listeners are never probed. Markhor's own
ports, each agent's private server port (OpenCode serve) and auth-like commands (login, oauth, sso) are excluded.
A listener counts if `GET /` answers HTTP within 1 s.
Source: Zeron marker filter and exclusions (`comet/crates/proto/src/preview.rs:9-17`; `comet/crates/preview/src/service.rs:163-164`;
`comet/crates/preview/src/discovery.rs:42-59`). T3 probes only terminal-owned pids, "binary RPC servers can crash"
(`t3code/apps/server/src/preview/PortScanner.ts:532-533,685-692`).

B2 (Must). Scan only while a Preview pane is open for that chat, every 2 s, plus once when a script prints a URL.
Zero scans when no pane is open.
Source: T3 polls every 3 s while a client holds a retain (`PortScanner.ts:52,795-800`); Zeron every 2 s always
(`service.rs:325,385`).

B3 (Must). Open: found servers are chips in the pane ("web · 5173"). A URL like `http://localhost:5173` in script or
terminal output, or in a reply, gets "Open preview". The address bar takes a loopback port or path on that machine;
any other http(s) URL opens as a normal new tab, never through the gateway.
Source: T3 per-script `previewUrl`/`autoOpenPreview` (`t3code/packages/contracts/src/project.ts:41-42`); T3 address
bar rules (`t3code/packages/shared/src/preview.ts:148-213`).

B4 (Must). The gateway: a second listener on the same private address as Markhor, one port per open preview from a
small pool (10 slots). Each slot is its own origin, so a preview page's storage and scripts are apart from the Markhor
UI and from other previews. A slot maps to exactly one upstream `127.0.0.1:<port>` or `[::1]:<port>`, chosen by
Markhor; the request never names the upstream.
Source: Zeron never takes the upstream from the request (`service.rs:447-449`) and binds loopback only
(`comet/crates/preview/src/proxy.rs:269-285`). T3 has no proxy and calls one "planned"
(`t3code/apps/web/src/browser/browserTargetResolver.ts:35-39`).

B5 (Must). Sign-in per slot: the UI asks the API (bearer) for a ticket, single use, 60 s, bound to device and slot.
The pane loads `/__markhor/enter?ticket=…`; the gateway sets an HttpOnly, SameSite=Strict cookie for that slot and
redirects to the app path, so the ticket leaves the URL. Requests without a valid cookie get a 401 page and are
never forwarded. The cookie lasts 12 h and dies on Close, slot reuse or device revoke.
Source: Zeron's proxy has no auth and relies on loopback (`proxy.rs:86-101`); that does not hold over Tailscale.

B6 (Must). Forwarding rules: Host becomes `localhost:<port>` (dev servers check it); `X-Forwarded-Host` and
`-Proto` are set; absolute `Location: http://localhost:<port>` is rewritten to the slot; WebSocket upgrades are
tunnelled, so HMR works. The Markhor cookie is removed before forwarding. Upstream `Set-Cookie` named `__markhor…` is
dropped. `X-Frame-Options` and CSP `frame-ancestors` are replaced to allow only the Markhor UI origin.
Source: Zeron header handling and upgrade tunnel (`proxy.rs:102-155,205-250`); Zeron does not touch frame headers
(it uses native webviews).

B7 (Must). Where it shows: desktop browser, an iframe pane with `sandbox` (scripts, forms, same-origin of the slot,
popups to new tabs; no top navigation). Desktop app, the same pane, with "Pop out" to a native window that has no
page bridge, http(s)-only navigation, downloads off and camera, mic and notifications denied. Phone, a full-screen
sheet with "Open in Safari" (fresh ticket).
Source: T3 guest hardening and permission allowlist (`t3code/apps/desktop/src/window/DesktopWindow.ts:498-514`;
`t3code/apps/desktop/src/preview/BrowserSession.ts:20-30`); Zeron navigation policy (`comet/crates/ui/src/browser/macos.rs:227-241,360`).

B8 (Must). Limits: 128 connections per slot, 15 s to read headers, 5 s to connect upstream, 32 MiB request body. A
slot with no request for 30 min closes. If the upstream port goes away, the pane says "web · 5173 stopped" with
Retry; a different process now on that port is not served until re-found by B1.
Source: Zeron limits and stale-port check (`proxy.rs:21-23,303-326`; `service.rs:439-446`).

B9 (Should). Pane controls: reload, back, forward, copy URL, open in new tab, and width presets (phone 390, tablet
820, full) on desktop.
Source: T3 presets (`t3code/packages/contracts/src/preview.ts:48-66`).

B10 (Should, desktop app). "Screenshot to chat": captures the preview into the composer as an attachment (wave 2
attachments). Hidden in a plain browser, which cannot capture a cross-origin frame.
Source: T3 pick and screenshot is Electron-only (`t3code/apps/desktop/src/preview/PickPreload.ts`; `t3code/packages/contracts/src/ipc.ts:878-923`).

B11 (Later). Element picking, console and network logs, dark-mode emulation, agent-driven preview tools over the
[MCP server](2026-10-26-wave-5-agent-mcp-server.md) (T3's 19 `preview_*` tools, `t3code/apps/server/src/mcp/toolkits/preview/tools.ts:61-350`),
Mac previews through the hub.

## Markhor today
- No preview, port scan or gateway (grep for preview, lsof, listen ports in `crates/server/src` found nothing).
- Script runs record their process group and start marker (`crates/server/src/scripts/script-run-row.rs:25-45`);
  start markers can be read per pid (`crates/server/src/process/process-marker.rs:13`). No `MARKHOR_ORIGIN` yet.
- The hub's peer proxy already forwards with a header allowlist and drops the browser's credentials
  (`crates/server/src/peer/peer-proxy.rs:17-27`). Its pattern fits the gateway; its routes do not.
- The bearer token lives in the UI origin's localStorage (`apps/web/src/auth/auth-token.ts:5-16`), so preview pages
  must never be served from that origin.
- The desktop shell lets web content load any http URL (`apps/desktop/src-tauri/Info.plist:5-8`) and opens only
  http, https and mailto outside (`apps/desktop/src-tauri/src/window/external-links.rs:10-11`).

## Edge cases
- Phone over Tailscale: the slot URL uses the same host the phone used for Markhor (MagicDNS name or 100.x address).
- Cookies are per host, not per port: two previews' own app cookies can collide, as on plain localhost. Markhor's
  slot cookies have per-slot names and are HttpOnly.
- Vite and Next check Host and HMR origin: B6's Host rewrite covers Vite; Next dev's absolute asset URLs are fixed
  by the Location rewrite only for redirects; body URLs are not rewritten (listed in Not verified).
- The dev server binds `0.0.0.0`: still reached through loopback; Markhor never forwards to other interfaces.
- Mac asleep: the Mac's slots stop; the phone shows "Mac offline".
- Two devices: each gets its own ticket and cookie for the same slot. Close on one device does not end the other's.
- Crash: slots are memory only. After restart the pane re-finds servers (B1) and asks for a new ticket.
- Agents: Claude and Codex start servers through their own shell tools; those inherit `MARKHOR_ORIGIN` from the agent
  spawn. A server started outside Markhor is not listed; the address bar can still open a confirmed port.

## Performance budget (S40)
| What | Target | How measured |
| --- | --- | --- |
| Pane open to first upstream byte (ticket + redirect) | p95 ≤ 250 ms on loopback | S40: bench dev server |
| Gateway overhead per request | p95 ≤ 5 ms; 200 small assets ≤ +10% load time | S40 |
| HMR message through the tunnel | ≤ +5 ms | S40 WebSocket echo |
| One scan (lsof or /proc) with 200 processes | ≤ 150 ms, ≤ 30 ms CPU | S40 |
| No pane open | 0 scans, 0 timers, gateway idle | S6 trace |
| Gateway memory | ≤ 4 MiB + 64 KiB per connection | S40 RSS |

Bench group `preview` in `tools/bench/src/bench-groups.ts`.

## Their bugs to avoid
- T3's server browser loads any http(s) URL, loopback and metadata addresses included (`t3code/packages/shared/src/preview.ts:205-211`).
  Lesson: B4 upstreams are loopback ports Markhor found, nothing else.
- Zeron's proxy trusts any local process (`proxy.rs:86-101`). Lesson: B5 sign-in on every request.
- T3 keeps a headless Chromium per host and streams JPEG frames (`t3code/apps/server/src/preview/ServerBrowserStream.ts:28,71-80`).
  Lesson: the phone's own browser renders; the server only forwards bytes.

## Left out on purpose
T3's server-side Chromium, CDP screencast, 17 device presets and 19 automation tools (about 30k lines across
`apps/server/src/preview`, `apps/desktop/src/preview`, `apps/web/src/browser`). Zeron's WebRTC preview mesh, STUN
and edge signalling (`comet/crates/preview`, 4.4k lines). Tailscale already gives each device a direct path.

## Hard constraints
- H1. Upstream is only `127.0.0.1` or `::1`, port ≥ 1024, found by B1 or confirmed by a person, never Markhor's own
  ports or an agent's private server port. No other host, ever.
- H2. Preview content is never served from the Markhor UI origin. Gateway origins are never in Markhor's CORS list.
- H3. The gateway binds only the private address Markhor uses and is off when Markhor runs with `--allow-public-bind`.
- H4. No Markhor bearer, ticket or cookie is forwarded upstream. Tickets are single use and never logged.
- H5. Logs keep slot, port, status and timing; never paths with query strings, bodies or cookies.
- H6. Revoking a device ends its slot cookies within 5 s.
- Files named `preview-*`, each under 200 lines. The marker env on agent spawns is an adapter change (Depends on: integrator).

## Acceptance checklist
- [ ] A Vite server started by a script appears within 2 s of the pane opening; an unmarked server does not (B1, B2).
- [ ] With no pane open, the S6 trace shows no scans (B2).
- [ ] A request naming another host or port is refused; `169.254.169.254` is unreachable (H1).
- [ ] Without the slot cookie the gateway answers 401 and forwards nothing (B5).
- [ ] A preview page cannot read Markhor's token or call the API (H2).
- [ ] Vite HMR updates the phone preview over Tailscale (B6).
- [ ] The pop-out window has no page bridge and refuses downloads (B7).

## Not verified
- That Next.js, Rails and Django dev servers work behind a Host rewrite without body rewriting.
- That Safari on iOS keeps SameSite=Strict cookies inside an iframe on another port of the same host (same-site, so expected).
- Reading another process's environment for the marker on macOS without extra rights (Zeron uses `ps`, `discovery.rs:551-578`).
