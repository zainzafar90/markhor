# Wave 6: Spaces

2026-10-26. Behaviour spec. Sources: T3 Code @e9d61252, Zeron @4443e6b, Markhor main @17d6416.

## Goal
Zain runs 3 to 4 projects at once across the VPS and the Mac. A space is a named set of projects from any machine
("Markhor", "Meelio", "Fun"). Switching to a space narrows the sidebar, new-chat defaults and search ranking to it, so
one context is in view at a time, without hiding anything that needs him.

What "space" means is an open question (index, question 5): in Zeron a space is one device plus one folder, which
Markhor already has as a project per environment. This spec proposes the named-set meaning and keeps Zeron's
cross-machine project grouping as B6.

## Behaviours

B1 (Must). A space has a name, a colour dot, an ordered list of projects (each is an environment plus a project
id), and a "Chats without a project" switch. A project can be in more than one space. "All" always exists and is the
default.
Source: Zeron's `Space` is a (device, folder) pair, "the unit of organization in the sidebar"
(`comet/crates/proto/src/entities.rs:105-145`); its UI calls them projects ("All projects",
`comet/crates/ui/src/shell/spaces.rs:4664`). T3 has no space concept, only project grouping
(`t3code/packages/contracts/src/settings.ts:68-74`).

B2 (Must). Switch from a picker at the top of the sidebar (name, colour, count waiting), from the palette ("Switch
to space…", fuzzy), and with shortcuts registered in the shortcut editor ("Next space", "Previous space",
unassigned by default so they collide with nothing).
Source: Zeron switches with a filter dropdown, "Search projects…", ↑↓ and ⏎, and has no switch shortcut
(`spaces.rs:3052-3068,3966-3990`).

B3 (Must). Inside a space:
- The sidebar shows only its projects' chats, pinned chats included.
- A new chat defaults to the space's first project, and to the last one used in that space after that.
- The palette and project search rank the space's projects first but still find everything.
- Archive and worktree views are not scoped.
Source: Zeron's filter scopes the sidebar only, not tabs, and the new-session space picker follows it
(`spaces.rs:1-9,3092-3110`).

B4 (Must). Nothing that needs Zain is hidden. The picker shows "3 waiting elsewhere" when chats outside the space
need attention, and one tap lists them. Desktop and push notifications ignore spaces. The favicon counts all.
Source: Markhor attention favicon and notifications (`apps/web/src/shell/use-attention-favicon.ts`, `apps/web/src/push/`).

B5 (Must). Create, rename, reorder and delete spaces. Delete removes only the space; projects and chats stay. Adding
a project to a space is a checkbox list grouped by machine, offline machines included and marked.
Source: Zeron's Remove "permanently deletes its {count} sessions on {device}. This can't be undone."
(`spaces.rs:8941-8945`).

B6 (Should). The same repo on two machines shows as one heading with a chip per machine ("markhor · VPS · Mac"),
matched by the git remote URL. Each chat row says which machine it is on. A setting turns this off.
Source: Zeron groups spaces by repository across devices (`comet/crates/proto/src/view.rs:202-207`). T3 groups by
repository by default (`settings.ts:68-74`; `t3code/packages/client-runtime/src/state/projectGrouping.ts:287`).

B7 (Should). Spaces are stored on the hub, so the phone and the Mac see the same set. The active space is view
state: it lives in the URL (`?space=`), so each window and device can show a different one.
Source: ENGINEERING.md (shareable view state in the URL; the server owns durability).

B8 (Later). Per-space default agent, account and model; a space wallpaper or theme; rules ("new projects under
~/projects/fun go to Fun").

## Markhor today
- The sidebar groups chats by environment and project, with Pinned, Active, Settled and Snoozed sections and a cap
  with "more projects" (`apps/web/src/conversations/sidebar-groups.ts:7-31,109-110`).
- A text filter for projects searches the server, debounced 250 ms (`apps/web/src/conversations/project-filter.tsx:3-36`).
- Pins and snooze are server marks per chat (`crates/server/src/conversation/conversation-marks.rs`).
- Hub peers and direct pairings both appear as environments (`apps/web/src/environments/use-hub-peers.ts`,
  `environment-spec.ts`). No user-level settings are stored on any server; device settings use localStorage.

## Edge cases
- Without a hub (direct pairings only): spaces are stored on the page's own server and list projects from any
  environment the browser reaches; another browser sees them only on that server.
- A project removed on its machine: it disappears from every space with a quiet note "1 project removed".
- An offline machine: its projects stay in the space, marked offline, as the sidebar does today.
- A moved chat (wave 6 move) follows its project on the target if that project is in the space; otherwise it shows
  under "waiting elsewhere" if it needs attention.
- Phone: the picker is the sidebar's first row; switching closes the drawer only if the user picks a chat.
- Two windows: each has its own `?space=`.
- Large: 20 spaces, 50 projects, 1,000 chats across two machines.

## Performance budget (S56)
| What | Target | How measured |
| --- | --- | --- |
| Switch to sidebar painted, 50 projects, 1,000 chats | p95 ≤ 100 ms | S56, Playwright |
| Server requests on switch | 0 (filtering is client-side over loaded data) | S56 request count |
| Stored size, 20 spaces | ≤ 8 KiB | S56 |

## Their bugs to avoid
- Zeron's Remove deletes every session in the space and can't be undone (`spaces.rs:8941-8945`). Lesson: B5.
- Zeron's Remove counts only one space's chats while a row stands for a repo across devices (`spaces.rs:8936`).
- Zeron calls them spaces in code and projects in the UI (`spaces.rs:4664`). Lesson: one word in the UI.

## Left out on purpose
Zeron's organize options (by device, by project, display toggles, `spaces.rs:4297-4309`), named sidebar sections
(Markhor has pins and folds), and T3's three grouping modes.

## Hard constraints
- Spaces never delete or move projects or chats.
- New hub-stored user settings and their routes are contract changes for the integrator; adding a forwarded route
  through the hub needs Zain's OK (`crates/server/src/peer/peer-route.rs:4-20`).
- Files named `space-*`, components under 200 lines.

## Acceptance checklist
- [ ] Create a space with projects from two machines; switching shows only them (B1, B3).
- [ ] "Waiting elsewhere" appears for an out-of-space chat that needs attention; notifications still fire (B4).
- [ ] Deleting a space leaves every project and chat (B5).
- [ ] The same repo on VPS and Mac shows as one heading with two chips (B6).
- [ ] Phone and Mac see the same spaces; two windows can show different ones (B7). S56 passes.

## Not verified
- Whether matching by remote URL handles ssh vs https forms of one repo (needs normalising).
- How many projects Zain keeps per machine; the S56 sizes are guesses.
