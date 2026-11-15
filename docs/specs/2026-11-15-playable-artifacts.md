# Playable artifacts: a page the agent built opens and runs in the chat

When an agent shows an HTML page it built, the chat shows a file name and a size. Zain's direction (15 November
2026): do what the Claude app does. The card has a play button, and the page becomes live and interactive beside
the chat. This is step one. A canvas of several pages side by side is step two and is not in this change.

## What others do

- **Claude app:** an artifact is a self-contained page rendered in a sandboxed frame on its own origin, with scripts
  allowed and network limited to a short list of library hosts. It opens in a side panel and can go full screen.
- **T3 Code** and **Zeron** have no playable pages; they show files and images.
- We do the Claude shape with what Markhor has: `show_file` cards, the project file reads, and short-lived links.

## What counts as a page

A file shown with `show_file` whose name ends in `.html` or `.htm`, is a regular file inside the chat's folder, and
is at most 5 MiB. `.svg` stays an image. `.md` is not in this change.

## Behaviour

**The card.** A page card shows the page's title (its `<title>`, else the file name), the file name and size, and a
Play button. On the web the card also shows a still preview: the same page in a frame with scripts off, scaled
down, not interactive, loaded only when the card is on screen. On the phone the card has no live preview (one web
view per card is too heavy): it shows the title, a page mark and Play.

**Playing.** Play opens the page live:
- Web and desktop: a side panel beside the chat, resizable, with the title, Reload, Open in full window and Close.
  On a narrow window it opens full screen.
- iPhone: full screen, with the title, Reload and Close.
- The page runs with scripts on. Reload fetches the file again. When the agent's turn that touched the file ends,
  or the same path is shown again, an open page reloads itself and keeps its panel.

**The Artifacts list.** Pages sort first and carry a "Page" mark. Tapping one plays it.

**The agent.** The `show_file` description gains one sentence: a self-contained `.html` page shown this way can be
played in the chat, so prefer one page with inline CSS and JavaScript when a page explains better than text.

## The sandbox (the part that must not be wrong)

A played page is untrusted code written by an agent. It must not be able to read or act as the user in Markhor.

- **Own origin, no credentials.** The page is served from a dedicated route under a short-lived, unguessable link
  minted for one file by an authenticated call. The response carries
  `Content-Security-Policy: sandbox allow-scripts allow-forms allow-pointer-lock allow-modals`, so the browser
  gives it an opaque origin even if the URL is opened directly. It is framed with a matching `sandbox` attribute
  and never with `allow-same-origin`, `allow-top-navigation` or `allow-popups`.
- **No way back to Markhor.** The link works only for that one file and only for `GET`. No cookie, token or header
  of the user's session is accepted or needed on that route, and the route sets
  `Cross-Origin-Resource-Policy: same-site` only where the frame needs it. The page cannot call Markhor's API: it
  has no token, and the API refuses requests without one.
- **Network.** The same header limits what the page may load:
  `default-src 'none'`; scripts and styles inline plus `https://cdnjs.cloudflare.com`, `https://cdn.jsdelivr.net`,
  `https://unpkg.com`, `https://cdn.tailwindcss.com`, `https://code.jquery.com`; styles and fonts also from
  `https://fonts.googleapis.com` and `https://fonts.gstatic.com`; images from `data:` and `blob:` and the same
  hosts; `connect-src 'none'`; `form-action 'none'`; `base-uri 'none'`. Nothing else. A page that needs another
  host shows the browser's blocked-resource behaviour; the panel says "Some content was blocked" when the frame
  reports a violation, if that is cheap to detect.
- **Framing.** The route allows framing only by Markhor's own shell (`frame-ancestors` set to the server's own
  origin and the desktop app's origin). The shell's own `frame-ancestors 'none'` stays.
- **Other files.** A page cannot load sibling files from the project (`./app.js`, `./logo.png`): the link is for
  one file. This is the main limit of step one and the reason the agent is told to write one self-contained file.
- **Phone.** The page loads in a web view with a non-persistent data store, JavaScript on, no script bridge, no
  file access, and navigation limited to the link itself. A tapped link to another site opens in the system
  browser after the user confirms. The same response header applies.
- **Lifetime.** A link lasts 10 minutes and is extended while the panel is open (one renewal call a few minutes
  before it ends, only while visible). Links are kept in memory, capped per chat and in total, and die with the
  server.
- **Limits.** The route is rate limited as the media links are. Responses are `no-store` and `nosniff`, with
  `Content-Type: text/html; charset=utf-8` only for files that pass the page check.

## Edge cases

- The file is gone, too large, not HTML by its bytes, or a symlink: the card shows "not available" and Play is off.
- The switch "Agents can show files" is turned off: existing cards still play (the file read does not depend on
  the tool being on).
- The page tries to navigate the top window, open a popup, or submit a form elsewhere: blocked by the sandbox.
- An older phone or web client sees an ordinary file card, as today. No contract field is required to load a chat.
- The chat moves to another machine: the page plays from wherever the chat's folder now is, or is "not available".
- Two panels: one page plays at a time per chat; playing another replaces it.

## Budgets

- No new process, timer, table or journal event. One route, one link kind, a few headers.
- Agent tokens: one added sentence in an existing tool description.
- A card adds no request until it is on screen; the still preview is one fetch and is dropped when off screen.
- Layout shift 0: the card's size is fixed before the preview loads, and opening the panel does not move the
  composer's text field.

## Not in this change

- The canvas (several pages side by side), public share links, pages that save data, version history.
- Loading sibling project files into a page, and Markdown pages.
- Android.

## The calls (so server, web and phone can be built at once)

- `POST /v1/conversations/{id}/pages` with `{"path": "<path as the card gave it>"}`, authenticated as every other
  call. Reply: `{"link_id", "url": "/page/<link_id>", "title", "size", "expires_in_secs"}`. Refusals use the
  existing error shape: not found, unsupported (not a page), too large, rate limited.
- `POST /v1/pages/{link_id}/renew`, authenticated. Reply: `{"expires_in_secs"}`. Unknown or expired: not found.
- `GET /page/{link_id}`: no authentication; the page with the play headers above.
- `GET /page/{link_id}?still=1`: the same file with `sandbox` carrying no `allow-scripts` and `script-src 'none'`,
  for the web card's still preview.
- Fixtures for the two JSON bodies live with the other contract fixtures and are checked in Rust and on the web.

## Server as built (15 November 2026)

**Calls.** As above, with these refusals: a path that is absolute or has `..` is `invalid` (400); any symlink on
the way, even one pointing inside the folder, is `path_outside_home` (403); a missing file is `path_not_found` (404);
a folder is `invalid` (400); a name not ending `.html`/`.htm` or bytes that are not a page are `unsupported` (422);
over 5 MiB is `file_too_large` (422); signed out is `unauthorized` (401). Renew of an unknown, expired or junk id
is `not_found` (404). Fixtures follow the repo's names: `page-open-request.json`, `reply-page-open.json`,
`reply-page-renew.json`, checked in Rust (`file-fixture-table.rs`) and on the web (`page-link-contract.ts`).

**The file.** The path resolves against the chat's settled folder with `open_unlinked`, the walk `show_file` uses.
The link keeps the chat, the relative path and that folder, never the bytes. Every `GET` re-checks that the chat
still settles to the same folder, re-walks the path, re-reads at most 5 MiB and re-runs the page check, so Reload
shows the current file and a swap to a symlink, a PNG or a 6 MiB file is a bare 404.

**Page check.** Valid UTF-8, no NUL byte, and after an optional BOM, whitespace and whole `<!-- -->` comments the
text starts with `<!doctype html` (any case) or `<` and a letter. The title is the first `<title>` in the first
64 KiB, with `&amp; &lt; &gt; &quot; &#39;` decoded, whitespace collapsed, control characters dropped, at most 120
characters; otherwise the file name.

**Links.** 128 bits from `/dev/urandom` as 32 lowercase hex, found by map key only. In memory only. Life 10 minutes
from mint or renew; reads never extend it; renewals stop 12 hours after mint, as media links do. Caps: 8 per chat
(a ninth drops that chat's soonest-to-expire link) and 64 in all (then the soonest of any chat goes). `GET` reads
spend a 120-a-minute bucket; unknown ids spend their own 30-a-minute bucket, so guessing cannot starve playback.
Mint and renew spend the API's mutation bucket.

**Route.** `/page/{id}` is mounted beside `/v1`, outside the CORS layer and the web shell's headers; it reads no
`Authorization` header or cookie and sets none. `GET` and `HEAD` only (others 405). Refusals carry no body:
404 unknown, expired or no longer a page; 400 any query but `still=1`; 429 with `Retry-After`; 503 a read failure.

**Headers** (captured with curl from the fake-harness binary run with `--dev-origin http://localhost:5173`):

```
HTTP/1.1 200 OK
x-content-type-options: nosniff
cache-control: no-store
referrer-policy: no-referrer
content-security-policy: sandbox allow-scripts allow-forms allow-pointer-lock allow-modals; default-src 'none'; script-src 'unsafe-inline' https://cdnjs.cloudflare.com https://cdn.jsdelivr.net https://unpkg.com https://cdn.tailwindcss.com https://code.jquery.com; style-src 'unsafe-inline' https://cdnjs.cloudflare.com https://cdn.jsdelivr.net https://unpkg.com https://cdn.tailwindcss.com https://code.jquery.com https://fonts.googleapis.com; font-src https://cdnjs.cloudflare.com https://cdn.jsdelivr.net https://unpkg.com https://cdn.tailwindcss.com https://code.jquery.com https://fonts.gstatic.com; img-src data: blob: https://cdnjs.cloudflare.com https://cdn.jsdelivr.net https://unpkg.com https://cdn.tailwindcss.com https://code.jquery.com; connect-src 'none'; form-action 'none'; base-uri 'none'; frame-ancestors 'self' http://localhost:5173
content-type: text/html; charset=utf-8
cross-origin-opener-policy: same-origin
cross-origin-resource-policy: same-site
permissions-policy: accelerometer=(), autoplay=(), bluetooth=(), camera=(), clipboard-read=(), clipboard-write=(), display-capture=(), encrypted-media=(), fullscreen=(), gamepad=(), geolocation=(), gyroscope=(), hid=(), idle-detection=(), local-fonts=(), magnetometer=(), microphone=(), midi=(), payment=(), picture-in-picture=(), publickey-credentials-create=(), publickey-credentials-get=(), screen-wake-lock=(), serial=(), storage-access=(), usb=(), web-share=(), xr-spatial-tracking=()
content-length: 247
```

`?still=1` differs only in the policy's start: `sandbox; default-src 'none'; script-src 'none'; ...` (no sandbox
tokens at all, so no forms or modals either). `'unsafe-eval'` is left out: React with Babel standalone, Chart.js,
D3, Three.js, jQuery and the Tailwind script do not need it as far as we know; Alpine.js and Vue's in-browser
template compiler do, so pages built on those will not run.

**Framing.** `frame-ancestors 'self'` plus every `--dev-origin` and `--peer-origin` (the list the CORS layer
already validates; an origin with any character outside letters, digits and `:/.-[]` is dropped). `'self'` is
the origin the browser used for this response, so loopback HTTP and Tailscale HTTPS both work without reading
`Host`. The desktop shell and the Tauri phone shell load the chat from the server's own origin, so `'self'` covers
them; `tauri://localhost` only shows the server picker and is not listed. Checked in Chromium: framed from the
same origin the page runs with `self.origin == "null"`, cannot read `parent.location`, `localStorage` or cookies,
cannot open a popup, and `fetch('/v1/environment')` is stopped by `connect-src`; framed from another origin the
browser blocks it; the still frame runs no script.

**Through a hub.** Refused: `conversations/{id}/pages` and `pages/...` are not forwarded (404 "this route is not
forwarded to peers"), because the page URL belongs to the peer and the hub would need an unauthenticated proxy.
A client on the hub shows the card as "not available"; it plays when the client talks to that machine directly.

**Differences from the calls above.** Fixture names; the request fixture added; refusal codes as listed; a link
also ends when the chat's folder changes; `Cross-Origin-Resource-Policy: same-site` is sent on every page (it does
not affect framing); renew is allowed to any signed-in, unrevoked device, because Markhor has no per-chat access
list; style hosts add only `fonts.googleapis.com`, font hosts only `fonts.gstatic.com`, images the five CDNs.

## Threat notes (what a page can still do)

- **Burn CPU and memory** in its frame (loops, huge canvases). Clients: one page per chat, Close always works, and
  the still preview has no scripts.
- **Show a convincing fake login or "Markhor needs your token" form.** Clients: a fixed "Agent-built page" label
  in the panel chrome outside the frame, and never ask for a secret inside the panel area.
- **Load any script, style or image from the five CDNs**, including other people's packages, which may track the
  viewer by IP. Nothing stops a page from pulling a malicious npm package by name.
- **Leak what the user types into the page**: `connect-src`, `form-action` and navigation are closed, but an image
  or font request to a CDN can carry data in its path (unpkg and jsDelivr serve arbitrary package paths, and their
  logs see the request). Treat anything typed into a page as visible to the CDNs.
- **Message the parent** with `postMessage`. Clients: ignore messages from the frame, or check `event.source` and
  treat the data as untrusted.
- **See the parent's URL path** in `document.referrer` (never the `#token=` fragment, which browsers strip).
  Clients: set `referrerpolicy="no-referrer"` on the frame so the chat path is hidden too.
- **Use `alert`/`confirm`** (`allow-modals`) to nag. Clients: acceptable; Close still works.
- **Read anything in its own file**: the agent wrote it, so secrets the agent pasted in are visible to the page.
- **Anyone holding the link** can load the page for up to 10 minutes (renewals up to 12 hours) without signing in.
  The link is a credential: clients keep it out of logs, history and shared URLs.
- **A title is agent text.** Clients render it as text, never as HTML.

## Live check, 15 November 2026

A real Claude Code turn wrote `pulse.html` and called `show_file`; the chat showed the page card. In Chromium
(Playwright) the still preview rendered, Play opened the panel, and inside the playing frame: `self.origin` was
`null`, reading `parent.location` and `localStorage` threw `SecurityError`, `document.referrer` was empty, a
`fetch` to `/v1/conversations` was blocked, and the page's button and slider worked
(`docs/evidence/2026-11-15-pages-live/web-real-agent-page-playing.png`). A resumed turn after a server restart
called `show_file` at once, with the run starting in about 0.5 s. Not covered: WebKit (the desktop shell and
Safari) and the iPhone app against a real server. The Claude desktop app's built-in browser pane blocks these
frames itself (`ERR_BLOCKED_BY_CLIENT`) and shows a blank page; that is the pane, not Markhor.
