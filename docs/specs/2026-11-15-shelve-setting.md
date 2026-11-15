# Shelve setting

One rule decides when a chat leaves the Deck for the Shelf, on web and phone. It replaces the fixed 2 hour rule.

## Rule

A chat shelves for being idle when all hold: idle, read, no attention, quiet longer than "Shelve chats after" (1, 3 default, 7, 14 days, Never), and nothing holds it. Held: pinned, marked Keep on Deck, or has an open PR while "Keep chats with open PRs on the Deck" is on (default on). A due snooze return still wins. Helpers stay hidden under their parent.

The web sidebar's Settled fold uses the same rule. On the web the Deck holds six cards; a chat moved only for room is listed first on the Shelf under "Deck full" and counted on the Shelf tab. The phone has no cap.

## Where it lives

Per device: web storage and iPhone defaults. The phone passes a `ShelfRule` to the core, which decides. Shared vectors in `crates/mobile-core/src/inbox/inbox-shelf-vectors.json` are read by both test suites. `open_pr` on the chat summary is the only server change.

## Source

T3 Code (MIT): `packages/contracts/src/settings.ts`, `environment.ts`, `apps/web/src/components/threadActionMenu.logic.ts`.
