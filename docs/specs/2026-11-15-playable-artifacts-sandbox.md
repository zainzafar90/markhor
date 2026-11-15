# Playable artifacts: the sandbox as built and reviewed

Companion to [the playable artifacts spec](2026-11-15-playable-artifacts.md): the headers a played page really
gets, what a page can still do in each engine, and the review that shaped them.

## Headers

From the release fake-harness binary (`serve --harness fake`, no dev origin), with
`Sec-Fetch-Dest: iframe`, `date` dropped. Wrapper, play:

```
200 OK
cache-control: no-store
content-length: 339
content-security-policy: sandbox allow-scripts allow-forms allow-pointer-lock allow-modals; default-src 'none'; frame-src 'self'; style-src 'sha256-Apyktckb/ejvW5DD4ynkj/+N2CGpcPZ9BpOdXuy4prk='; base-uri 'none'; form-action 'none'; webrtc 'block'; frame-ancestors 'self'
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
content-length: 290
content-security-policy: sandbox; default-src 'none'; frame-src 'self'; style-src 'sha256-Apyktckb/ejvW5DD4ynkj/+N2CGpcPZ9BpOdXuy4prk='; base-uri 'none'; form-action 'none'; webrtc 'block'; frame-ancestors 'self'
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
`(response-origin)` crashed Chromium's renderer when the child page made an `RTCPeerConnection`. ## Threat notes (what a page can still do)

Proof page: `crates/server/tests/fixtures/page-hostile.html`, played through the release binary in Playwright
Chromium 1248 and WebKit 2370 (Playwright 1.64), framed the way the web client frames it, other hosts routed to a
recorder, a local TCP and UDP listener for preconnect and STUN.

- **Closed in both engines: leaving by navigation.** `location.replace`, `location.href =`, a clicked
  `<a href="https://example.com">`, `<meta http-equiv=refresh>` and a form `GET` are refused by the wrapper's
  `frame-src 'self'` (Chromium shows the frame's error page; WebKit keeps the page); `window.open` returns `null`
  (no `allow-popups`); `top.location =` throws `SecurityError`. No request reached another host. Before the
  wrapper the first four loaded `example.com` in both engines. A top-level visit to `/page/{id}` gets the same
  wrapper; a top-level visit to `/page/{id}/content` is a bare 400. The page still renders and runs scripts,
  loads a jsDelivr script, and `?still=1` runs none.
- **Same-origin navigation is not closed.** `frame-src 'self'` cannot name a path, so the page may navigate its
  frame to other paths on the server. Every same-origin HTML response is guarded: the shell sends
  `frame-ancestors 'none'`, media and attachments send `sandbox` and `default-src 'none'`, the API answers JSON
  without a token, and the preview gateway lives on other ports. A new route that serves HTML must keep that.
- **Closed in Chromium only: WebRTC.** `webrtc 'block'` is in both policies, but both engines still log it as an
  unrecognised directive. What stops STUN and TURN in Chromium is `Connection-Allowlist` on the content (no
  packet reached the listener). WebKit (Safari, the Mac app's WKWebView, the iPhone) sent STUN binding and TURN
  allocate requests: a page can put typed text in a TURN user name or an ICE server host name.
- **DNS prefetch and preconnect.** `X-DNS-Prefetch-Control: off` is on every page response, and turning it off
  cannot be undone by the page in Chromium or WebKit. In Chromium, `Connection-Allowlist` covers resource hints
  and no preconnect reached the listener (Playwright's Chromium also runs with background networking off, so this
  is not a proof). WebKit preconnected to the listener despite `default-src 'none'` and the header: preconnect
  (and the DNS lookup for its host) stays open on WebKit. `prefetch`, `preload` and `modulepreload` fall under
  `default-src` / `script-src` in both engines (refused); `prefetch-src` is obsolete and not sent; `<link
  rel=prerender>` and speculation rules did not fetch from a sandboxed frame.
- **Burn CPU and memory** in its frame (loops, huge canvases). Clients: one page per chat, Close always works, and
  the still preview has no scripts.
- **Show a convincing fake login or "Markhor needs your token" form.** Clients: a fixed "Agent-built page" label
  in the panel chrome outside the frame, and never ask for a secret inside the panel area.
- **Load any script, style or image from the five CDNs**, including other people's packages, which may track the
  viewer by IP. Nothing stops a page from pulling a malicious npm package by name.
- **Leak what the user types into the page**: through an image or font path on a CDN (unpkg and jsDelivr serve
  arbitrary package paths, and their logs see the request), and on WebKit through WebRTC and preconnect. Treat
  anything typed into a page as visible outside.
- **Message the parent** with `postMessage`. Clients: ignore messages from the frame, or check `event.source` and
  treat the data as untrusted.
- **See the parent's URL path** in `document.referrer` (never the `#token=` fragment, which browsers strip).
  Clients: set `referrerpolicy="no-referrer"` on the frame so the chat path is hidden too.
- **Use `alert`/`confirm`** (`allow-modals`) to nag. Clients: acceptable; Close still works.
- **Read anything in its own file**: the agent wrote it, so secrets the agent pasted in are visible to the page.
- **Anyone holding the link** can load the page for up to 10 minutes (renewals up to 12 hours) without signing in,
  and can frame `/page/{id}/content` without the wrapper on a site of their own. The link is a credential:
  clients keep it out of logs, history and shared URLs, and the server keeps it out of its logs.
- **A title is agent text.** Clients render it as text, never as HTML.

## Review, 15 November 2026

An independent review (Sol) found six problems; all were confirmed from the code and fixed on `pages-review-fixes`.

1. **High: a top-level page could get the Mac app's native commands.** A pairing link kept its path, so
   `markhor://pair?link=<server>/page/<id>#pair=x` loaded an agent page as the main window, where the
   `${origin}/*` capability and origin-only token checks let it read the Keychain token. Fix: pairing and every
   server load go to the shell root with only `#pair=` / `#token=` kept; one rule, `{origin}/{index.html}?`,
   scopes the native capability (desktop and the Tauri phone shell) and every command guard, so `/page/**` gets
   nothing; a main frame that commits a page path is sent back to the chat. Commit `0ec25232a`.
2. **Medium: a page could navigate itself out.** Fix: the trusted wrapper with `frame-src 'self'`, content only
   as a frame; the Mac app cancels refused frame navigations instead of handing them to the browser. Commits
   `806eae187`, `0ec25232a`, `6e4db4cca`; the iPhone rule change in `cc3529796`.
3. **Medium: WebRTC and DNS prefetch were open.** Fix: `webrtc 'block'`, `X-DNS-Prefetch-Control: off` and
   `Connection-Allowlist` on the content. Closed in Chromium; WebRTC and preconnect stay open on WebKit (see the
   threat notes and `docs/debt.md`). Commits `806eae187`, `6e4db4cca`.
4. **Medium: iOS 17 to 18.3 could show the file picker.** Fix: pages do not play below iOS 18.4; the card says
   so and Play is off. Commit `cc3529796`.
5. **Medium: renewing near the 12 hour cap looped.** Fix: a renewal that grants no more than the two-minute lead
   ends renewing; the web client waits for expiry and mints once, backing off on 429 (server hint first, then 15
   and 30 s, four tries). The iPhone renews once per open and never looped. Renewals now spend a per-device bucket,
   not the shared mutation bucket. Commits `8f680281e`, `eef1fdc23`.
6. **Low: rejected renewals logged live link ids.** Fix: every logged request path goes through one redaction.
   Commit `eef1fdc23`.
