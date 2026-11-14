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
