# Playable artifacts: the sandbox as built and reviewed

Companion to [the playable artifacts spec](2026-11-15-playable-artifacts.md): the headers a played page really
gets, what a page can still do in each engine, and the review that shaped them.

## Headers

From the release fake-harness binary (`serve --harness fake`, no dev origin), with
`Sec-Fetch-Dest: iframe`, `date` dropped. Wrapper, play:

```
200 OK
cache-control: no-store
content-length: 374
content-security-policy: sandbox allow-scripts allow-forms allow-pointer-lock allow-modals; default-src 'none'; frame-src http://127.0.0.1:7420/page/{id}/content https://127.0.0.1:7420/page/{id}/content; style-src 'sha256-Apyktckb/ejvW5DD4ynkj/+N2CGpcPZ9BpOdXuy4prk='; base-uri 'none'; form-action 'none'; webrtc 'block'; frame-ancestors 'self'
content-type: text/html; charset=utf-8
cross-origin-opener-policy: same-origin
cross-origin-resource-policy: same-site
permissions-policy: accelerometer=(), autoplay=(), bluetooth=(), camera=(), clipboard-read=(), clipboard-write=(), display-capture=(), encrypted-media=(), fullscreen=(), gamepad=(), geolocation=(), gyroscope=(), hid=(), idle-detection=(), local-fonts=(), magnetometer=(), microphone=(), midi=(), payment=(), picture-in-picture=(), publickey-credentials-create=(), publickey-credentials-get=(), screen-wake-lock=(), serial=(), storage-access=(), usb=(), web-share=(), xr-spatial-tracking=()
referrer-policy: no-referrer
x-content-type-options: nosniff
x-dns-prefetch-control: off
```

Wrapper, still:

```
200 OK
cache-control: no-store
content-length: 329
content-security-policy: sandbox; default-src 'none'; frame-src http://127.0.0.1:7420/page/{id}/content https://127.0.0.1:7420/page/{id}/content; style-src 'sha256-Apyktckb/ejvW5DD4ynkj/+N2CGpcPZ9BpOdXuy4prk='; base-uri 'none'; form-action 'none'; webrtc 'block'; frame-ancestors 'self'
content-type: text/html; charset=utf-8
cross-origin-opener-policy: same-origin
cross-origin-resource-policy: same-site
permissions-policy: accelerometer=(), autoplay=(), bluetooth=(), camera=(), clipboard-read=(), clipboard-write=(), display-capture=(), encrypted-media=(), fullscreen=(), gamepad=(), geolocation=(), gyroscope=(), hid=(), idle-detection=(), local-fonts=(), magnetometer=(), microphone=(), midi=(), payment=(), picture-in-picture=(), publickey-credentials-create=(), publickey-credentials-get=(), screen-wake-lock=(), serial=(), storage-access=(), usb=(), web-share=(), xr-spatial-tracking=()
referrer-policy: no-referrer
x-content-type-options: nosniff
x-dns-prefetch-control: off
```

Content, play:

```
200 OK
cache-control: no-store
connection-allowlist: ("https://cdnjs.cloudflare.com/*" "https://cdn.jsdelivr.net/*" "https://unpkg.com/*" "https://cdn.tailwindcss.com/*" "https://code.jquery.com/*" "https://fonts.googleapis.com/*" "https://fonts.gstatic.com/*"); redirects=allow
content-length: 2228
content-security-policy: sandbox allow-scripts allow-forms allow-pointer-lock allow-modals; default-src 'none'; script-src 'unsafe-inline' https://cdnjs.cloudflare.com https://cdn.jsdelivr.net https://unpkg.com https://cdn.tailwindcss.com https://code.jquery.com; style-src 'unsafe-inline' https://cdnjs.cloudflare.com https://cdn.jsdelivr.net https://unpkg.com https://cdn.tailwindcss.com https://code.jquery.com https://fonts.googleapis.com; font-src https://cdnjs.cloudflare.com https://cdn.jsdelivr.net https://unpkg.com https://cdn.tailwindcss.com https://code.jquery.com https://fonts.gstatic.com; img-src data: blob: https://cdnjs.cloudflare.com https://cdn.jsdelivr.net https://unpkg.com https://cdn.tailwindcss.com https://code.jquery.com; connect-src 'none'; form-action 'none'; base-uri 'none'; webrtc 'block'
content-type: text/html; charset=utf-8
cross-origin-opener-policy: same-origin
cross-origin-resource-policy: same-site
permissions-policy: accelerometer=(), autoplay=(), bluetooth=(), camera=(), clipboard-read=(), clipboard-write=(), display-capture=(), encrypted-media=(), fullscreen=(), gamepad=(), geolocation=(), gyroscope=(), hid=(), idle-detection=(), local-fonts=(), magnetometer=(), microphone=(), midi=(), payment=(), picture-in-picture=(), publickey-credentials-create=(), publickey-credentials-get=(), screen-wake-lock=(), serial=(), storage-access=(), usb=(), web-share=(), xr-spatial-tracking=()
referrer-policy: no-referrer
x-content-type-options: nosniff
x-dns-prefetch-control: off
```

Content, still:

```
200 OK
cache-control: no-store
connection-allowlist: ("https://cdnjs.cloudflare.com/*" "https://cdn.jsdelivr.net/*" "https://unpkg.com/*" "https://cdn.tailwindcss.com/*" "https://code.jquery.com/*" "https://fonts.googleapis.com/*" "https://fonts.gstatic.com/*"); redirects=allow
content-length: 2228
content-security-policy: sandbox; default-src 'none'; script-src 'none'; style-src 'unsafe-inline' https://cdnjs.cloudflare.com https://cdn.jsdelivr.net https://unpkg.com https://cdn.tailwindcss.com https://code.jquery.com https://fonts.googleapis.com; font-src https://cdnjs.cloudflare.com https://cdn.jsdelivr.net https://unpkg.com https://cdn.tailwindcss.com https://code.jquery.com https://fonts.gstatic.com; img-src data: blob: https://cdnjs.cloudflare.com https://cdn.jsdelivr.net https://unpkg.com https://cdn.tailwindcss.com https://code.jquery.com; connect-src 'none'; form-action 'none'; base-uri 'none'; webrtc 'block'
content-type: text/html; charset=utf-8
cross-origin-opener-policy: same-origin
cross-origin-resource-policy: same-site
permissions-policy: accelerometer=(), autoplay=(), bluetooth=(), camera=(), clipboard-read=(), clipboard-write=(), display-capture=(), encrypted-media=(), fullscreen=(), gamepad=(), geolocation=(), gyroscope=(), hid=(), idle-detection=(), local-fonts=(), magnetometer=(), microphone=(), midi=(), payment=(), picture-in-picture=(), publickey-credentials-create=(), publickey-credentials-get=(), screen-wake-lock=(), serial=(), storage-access=(), usb=(), web-share=(), xr-spatial-tracking=()
referrer-policy: no-referrer
x-content-type-options: nosniff
x-dns-prefetch-control: off
```

The content still policy starts `sandbox; default-src 'none'; script-src 'none'; ...` (no sandbox tokens at all,
so no forms or modals either). `Connection-Allowlist` is sent on the content only: on the wrapper,
`(response-origin)` crashed Chromium's renderer when the child page made an `RTCPeerConnection`.

`frame-src` names the content path on both schemes, built from the request's `Host` (letters, digits and
`.-:[]` only, at most 255 bytes; otherwise `'self'`). `'self'` is not enough: Safari 26.5 and the Mac app's
WKWebView match nothing for `'self'` or a scheme-less host in a wrapper that its frame's `sandbox` attribute made
opaque, so until 15 November every page showed an empty frame there. Playwright's WebKit build allows it, which
hid the bug. The scheme is not known behind Tailscale Serve, hence both.

## Threat notes (what a page can still do)

Proof page: `crates/server/tests/fixtures/page-hostile.html`, played through the server binary in Playwright
Chromium 156 and WebKit 27.2, and in the system WebKit (macOS 26.5, the engine of Safari and the Mac app) through a
WKWebView harness, framed the way the web client frames it, other hosts routed to a recorder, a local TCP and UDP
listener for preconnect and STUN.

- **Closed in both engines: leaving by navigation.** `location.replace`, `location.href =`, a clicked
  `<a href="https://example.com">`, `<meta http-equiv=refresh>` and a form `GET` are refused by the wrapper's
  `frame-src` (Chromium shows the frame's error page; WebKit keeps the page); `window.open` returns `null`
  (no `allow-popups`); `top.location =` throws `SecurityError`. No request reached another host. Before the
  wrapper the first four loaded `example.com` in both engines. A top-level visit to `/page/{id}` gets the same
  wrapper; a top-level visit to `/page/{id}/content` is a bare 400. The page still renders and runs scripts,
  loads a jsDelivr script, and `?still=1` runs none.
- **Closed: same-origin navigation.** `frame-src` names `/page/{id}/content`, so `location.href = "/"` is refused
  in Chromium, Playwright WebKit and the system WebKit. Only the page's own content path stays reachable, with any
  query (a spent or missing ticket is a 404 or 400). Every same-origin HTML response is still guarded, in case a
  browser ignores the path: the shell sends `frame-ancestors 'none'`, media and attachments send `sandbox` and
  `default-src 'none'`, the API answers JSON without a token.
- **Content only through its wrapper.** Each wrapper response mints a one-use ticket (30 s, bound to the link and
  mode) into its child's URL, `/page/{id}/content?t=<32 hex>`. Content without a ticket is a bare 400, a spent,
  foreign or made-up ticket a bare 404. Browsers send no Fetch Metadata over plain HTTP on a non-local address,
  so the ticket is the check there. Checked over `http://100.x.y.z` and `127.0.0.1` in Chromium and WebKit: a
  top-level visit to content, a foreign page framing content and a top-level replay of a spent ticket are refused;
  a foreign page framing the wrapper never requests content (`frame-ancestors`); the real wrapper loads it. A
  non-browser client that fetches a wrapper can still use its ticket once; it runs nothing.
- **Network egress, 15 November 2026.** The proof page tries each channel below against a local TCP and UDP
  recorder (ports per channel) and writes what it saw into its own DOM. Ground truth is the recorder.

| Channel | iPhone app | Mac app (WKWebView) | Safari | Chromium |
|---|---|---|---|---|
| fetch, image, script to another host | closed: CSP, rule list | closed: CSP | closed: CSP | closed: CSP |
| lookalike CDN host | closed: CSP, rule list | closed: CSP | closed: CSP | closed: CSP |
| WebSocket, `sendBeacon` | closed: CSP, rule list | closed: CSP | closed: CSP | closed: CSP |
| WebRTC, page frame | closed: guard script | closed: guard script (1) | **open** | closed: `Connection-Allowlist` |
| WebRTC, `srcdoc` frame | closed: navigation refused, guard | closed: guard script (1) | **open** | closed (renderer crash) |
| WebRTC, blank frame | closed: `SecurityError` | closed: same | closed: same | closed: same |
| WebRTC, worker | closed: CSP refuses `blob:`/`data:` workers | closed: same | closed: same | closed: same |
| preconnect, page frame | closed: rule list | closed: rule list (4) | **open** (TCP) | no connect seen (2) |
| preconnect, `srcdoc` frame | closed: navigation refused | closed for other hosts (4) | **open** (TCP) | no connect seen (2) |
| dns-prefetch | unknown (3) | unknown (3) | unknown (3) | unknown (3) |

Runs: the iPhone Air simulator (iOS 26.4) through the opt-in `PageEgressProbeTests` (the real factory,
coordinator, rule list and guard, against the server over `127.0.0.1`); Playwright WebKit 27.2 and Chromium 156;
the system WebKit through a WKWebView harness, bare (Safari) and with the Mac app's rule list and guard; and a
debug build of the Mac app itself (own bundle id, a scratch settings file, a server whose shell frames the
hostile page). With the rule list and guard left out (`MARKHOR_PAGE_PROBE_BARE`), the iPhone sent STUN to the
recorder and opened both preconnect sockets; with them, nothing reached it. The bare system WebKit sent STUN from
the page and its `srcdoc` frame and opened all three preconnect sockets; with the Mac rules and guard, nothing.
Controls loaded in every run: a jsDelivr script and a `data:` image.

1. The Mac app adds `page-rtc-guard.js` to every frame with an opaque origin (page frames; not the shell or a
   same-origin dev preview). Checked in the system WebKit harness and in the Mac app build: the page's script ran
   (its `srcdoc` frame was made) and no STUN arrived. Both guards are JavaScript only: they delete `RTCPeerConnection`,
   `webkitRTCPeerConnection` and `RTCDataChannel` before page scripts run, which works only because the page
   cannot save a reference earlier. WKWebView has no public switch for WebRTC.
2. Playwright's Chromium runs with background networking off, so this is not a proof. A `srcdoc` frame that makes
   an `RTCPeerConnection` under the inherited `Connection-Allowlist` crashes Chromium 156's renderer (the page
   dies; nothing leaves). The page frame itself gets a peer connection with no candidates.
3. WebKit's network log does not show DNS. In Playwright WebKit the system resolver logged three lookups from
   WebKit (one answered, two refused), consistent with the CDN script and the two `dns-prefetch` hints, but the
   names are masked; the simulator's lookups did not show at all. Treat a hinted host name as visible to a DNS
   server. `X-DNS-Prefetch-Control: off` is still sent.
4. The Mac app installs `page-content-rules.json` on each window's WKWebView on macOS 14 and later (older WebKit
   drops `if-frame-url` and would block the whole app, so 13.x runs without it). In frames whose URL is
   `/page/<32 hex>` every load is blocked except the ticketed content document and script, style, font and image
   files from the CDNs. WebKit reports `srcdoc` and blank frames as `about:`, the shell's own diagram and preview
   frames included, so loads from `about:` frames other than documents are limited to the shell's origin and the
   CDNs: other hosts are refused, but WebKit counts every port on the server's own host (same registrable domain)
   as first party, so a page's `srcdoc` frame can still preconnect to another port on the user's own machine.
   The shell's `srcdoc` frames load nothing from other hosts in the Mac app (the diagram engine is same-origin;
   previews have no network by their own policy).

`prefetch`, `preload` and `modulepreload` fall under `default-src` / `script-src` in both engines (refused);
`<link rel=prerender>` and speculation rules did not fetch from a sandboxed frame. No header change helped WebKit:
`worker-src` already falls back to `script-src`, which refuses `blob:` and `data:` workers.
- **Burn CPU and memory** in its frame (loops, huge canvases). Clients: one page per chat, Close always works, and
  the still preview has no scripts.
- **Show a convincing fake login or "Markhor needs your token" form.** Clients: a fixed "Agent-built page" label
  in the panel chrome outside the frame, and never ask for a secret inside the panel area.
- **Load any script, style or image from the five CDNs**, including other people's packages, which may track the
  viewer by IP. Nothing stops a page from pulling a malicious npm package by name.
- **Leak what the user types into the page**: through an image or font path on a CDN (unpkg and jsDelivr serve
  arbitrary package paths, and their logs see the request), and in Safari (and every non-Chromium browser)
  through WebRTC and preconnect; the web player says so above the page. Treat
  anything typed into a page as visible outside.
- **Message the parent** with `postMessage`. Clients: ignore messages from the frame, or check `event.source` and
  treat the data as untrusted.
- **See the parent's URL path** in `document.referrer` (never the `#token=` fragment, which browsers strip).
  Clients: set `referrerpolicy="no-referrer"` on the frame so the chat path is hidden too.
- **Use `alert`/`confirm`** (`allow-modals`) to nag. Clients: acceptable; Close still works.
- **Read anything in its own file**: the agent wrote it, so secrets the agent pasted in are visible to the page.
- **Anyone holding the link** can load the page for up to 10 minutes (renewals up to 12 hours) without signing in,
  through its wrapper only (the ticket above). The link is a credential:
  clients keep it out of logs, history and shared URLs, and the server keeps it out of its logs.
- **A title is agent text.** Clients render it as text, never as HTML.

## Reviews, 15 November 2026

Sol's two passes found eight problems; all were confirmed and fixed.

1. **High: a top-level page could get the Mac app's native commands** through a pairing link that kept its path.
   Pairing and server loads now go to the shell root; one rule, `{origin}/{index.html}?`, scopes the native
   capability and every command guard, and a main frame that commits a page path goes back to the chat
   (`0ec25232a`).
2. **Medium: a page could navigate itself out.** The trusted wrapper and its `frame-src`; the Mac app cancels
   refused frame navigations (`806eae187`, `0ec25232a`, `6e4db4cca`, iPhone `cc3529796`).
3. **Medium: WebRTC and DNS prefetch were open.** `webrtc 'block'`, `X-DNS-Prefetch-Control: off` and
   `Connection-Allowlist`; WebKit needs the clients' guards and rule lists above (`806eae187`, `6e4db4cca`).
4. **Medium: iOS 17 to 18.3 could show the file picker.** Pages need iOS 18.4 (`cc3529796`).
5. **Medium: renewing near the 12 hour cap looped.** A renewal that grants no more than the lead ends renewing;
   renewals spend a per-device bucket (`8f680281e`, `eef1fdc23`).
6. **Low: rejected renewals logged live link ids.** One redaction for every logged path (`eef1fdc23`).
7. **Medium: content loaded without its wrapper over plain HTTP.** The one-use frame ticket above.
8. **Medium: the Tauri phone shells could show the file picker.** The web player shows "Open on another device to
   play" when the shell bridge says `mobile`, and mints no link.
