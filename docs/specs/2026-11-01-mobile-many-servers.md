# iPhone: use several servers at once

Status: draft for Zain, 2026-11-01. Replaces the "one server per install" line in `2026-10-29-mobile-native.md` (S1) and removes "multiple paired servers per install" from its non-goals.

## Why

Zain runs Markhor on a Mac and a VPS, each with its own Claude account. The phone can pair with only one, so reaching the other means unpairing and pairing again. Zain wants to work on both from the phone at the same time.

Zain chose direct pairing with each server over going through the VPS hub, so one server being down never takes the other away and folder picking works on both.

## References

Read 2026-11-01. T3 at `e9d61252`, Zeron at `4443e6b`.

| | T3 | Zeron | Taken |
|---|---|---|---|
| Servers | Many independent, all live (`apps/mobile/src/connection/registry.ts:225`) | One cloud account, many devices | T3 |
| List | Merged with a server filter (`features/home/ThreadListFilters.tsx:30`) | Merged | Merged, filter later |
| Label | Only with more than one server (`features/home/HomeScreen.tsx:595`) | Always | T3 |
| New chat | The project picks the server (`new-task-flow-provider.tsx:316`) | Device menu | T3 |
| Same server paired again | Refused if the id differs on re-pair (`onboarding.ts:111`) | n/a | Server id decides |
| Offline server | Search skips it, draft send queues (`NewTaskDraftScreen.tsx:265`) | "will send when it's back" | Sends queue |

Zeron's model needs a central cloud, which Markhor doesn't have.

## Goals

- One phone is paired with any number of servers at the same time.
- All their chats show in one Deck, and every action on a chat goes to that chat's server.
- A server that is offline, or has unpaired this phone, never stops the others working.
- The pairing already on the phone carries over without pairing again.
- With one server, the app looks and behaves as it does today.

## Non-goals

- A filter by server. Add it when the merged list feels crowded.
- Renaming a server on the phone.
- Going through the hub. Peers are not listed or used on the phone.
- Moving a chat between servers from the phone.
- Android. It keeps one server and must still build and work (see Android).

## Behaviour

**M1. Add a server.** Settings gains a Servers section with Add server, which opens the existing pair sheet: paste, QR or `markhor://pair`. A scan or deep link never claims alone, as today. The confirm line reads "Pair this phone with <host>?". A deep link while paired adds a server; it does not replace one.

**M2. The same server twice.** The core claims the code, holds the new token in memory, reads `environment_id` from `/v1/environment` with it, then picks the slot before saving anything:

- Same id as a saved server: replace that server's token. Unsent messages stay, also at a new address, because each one already names its server's id. Cached chats rebuild from the server and drafts follow today's re-pair rule.
- New id at a saved address (a reset or reinstalled server): replace that slot under today's same-address re-pair rule. No second row.
- New id at a new address: a new slot.
- The id can't be read: the code is already spent, so save a new slot anyway and match it later. If that turns out to be a server already saved, two rows show and Zain unpairs one. This is rare enough not to merge them automatically.

**M3. Server name.** `machine_name` from the server; if absent, the host. The name shows only when more than one server is paired.

**M4. Deck.** One list of every server's cards, using today's sections and order. Cards from different servers mix freely. With more than one server, each card shows its server name in its secondary line.

**M5. Opening a chat.** The chat, composer, approval sheet, question sheet, drafts, outbox and retry all work against the card's server. A card's identity is server plus chat id. Two servers may hold the same id without clashing.

**M6. Offline.** Each server has its own connection state. Chats from an offline server stay in the Deck from cache. The Deck banner names it: "VPS is offline. Its chats may be out of date." With two or more offline it reads "2 servers are offline." When all are offline the banner stays as it is today. A send to an offline server waits in that server's outbox with the existing Not sent rules.

**M7. Lost pairing.** A 401 from one server removes only that server and its cached data, as an unpair does today, and the notice names it: "VPS unpaired this phone." The pair screen appears only when no servers remain.

**M8. Remove a server.** Each row in Servers opens a detail with status and Unpair. The dialog reads "Unpair from <name>?" and "This removes this server's pairing and cached chats from this phone." Other servers are untouched. Removing the last server shows the pair screen, as today.

**M9. New chat.** The project list shows every server's projects, grouped by server name when more than one server is paired. Picking a project picks its server, and agents, models and permission choices then come from that server. Add folder asks which server first when more than one is paired, then browses that server only. Projects within a server are newest activity first, and the sheet opens on the newest across servers. An offline server shows as a header marked offline, with no projects under it, because the project list has no cache.

**M10. Catch up.** The away row and Catch up cover all servers, most urgent first. Counts are totals. Time away is the same for all.

**M11. Usage.** The Deck's usage island shows the fullest limit across all servers. With more than one server its label carries the server name, because each server has its own agent accounts. Others follow in the same order.

**M12. Background check.** Each run checks every server at the same time, and a slow or failing server does not stop the others. A notification opens the chat on the right server, and the text stays free of titles and chat content. Background refresh stops scheduling only when no servers remain.

**M13. Build row.** Settings > About stays as it is. Servers sits above About.

## Calls I made

- A cap on servers: none. The live connections only run in the foreground.
- Each `MarkhorClient` keeps its own small runtime, so removing a server shuts down cleanly and that class barely changes. The cost is two idle threads per server.
- A duplicate row after a failed id read is left for Zain to remove (M2).
- A banner wording and the card label placement above are mine. The design review may change them.
- Usage (M11) shows the fullest limit rather than one row per server, to keep the Deck's top bar as it is.

## Shape of the build

These are decided because they set the size of the work. The rest is left to the builder.

- `Session` and `MarkhorClient` stay one-server objects. Their 37 exported calls do not change.
- The claim path splits into claim and adopt so M2 can pick the slot in between. `keeps_sends_for` also accepts a matching server id, not only a matching address. Nothing is written until the slot is chosen.
- A new exported `MarkhorFleet` owns one `MarkhorClient` per server. It adds, removes and lists servers, merges inbox snapshots, usage and away, runs the background check, and gives the platform the client for a server.
- Each server has a slot: a stable id, its own cache folder and its own vault entry. The first slot keeps today's folder and today's Keychain account `pairing-v2`, so the current pairing carries over with no migration. Later slots use `core/servers/<slot>/` and `pairing-v2-<slot>`.
- Slots are found from the folders on disk. Each folder has a small `server.json` holding no secrets: server id, name and address. A damaged one only loses the label until the next connect.
- `InboxCard` and `AwayStop` gain a server id in the merged output, and cards gain a name. `UsageLimit` carries the name in its label. `AttentionAlert` already has a `pairing_id` unique to its server. `ProjectOption` gains its last activity time. The chat screen is handed the client for its server.
- `KeychainCredentialVault` takes an account name. Legacy migration stays on the first slot only.

## Security

- Each token sits in its own Keychain entry with today's protection.
- Tokens never appear in logs, errors or the slot file.
- A server only ever sees its own chats, drafts and requests. A test proves a send, approval and retry reach only the card's server.
- Unpairing one server wipes only its slot, and an owed wipe is per slot.

## Android

Android shares the core and keeps using `MarkhorClient` directly, which doesn't change. It must still build and pass its tests. Its multi-server work goes in `docs/debt.md` as a new row.

## Performance budget

- Merging 500 cards across two servers: under 8 ms on an iPhone 14 Pro in a release build.
- Launch to a painted Deck from cache with two servers: under 100 ms more than one server.
- Background check with two servers: finishes inside iOS's limit, with a 20 second cut-off per server.
- Suspended: no open connections, as today.

## Tests that must exist

- The current single pairing carries over with chats, drafts and outbox intact (a real upgrade on the phone too).
- Pair a second server, then the same server at a new address: no duplicate, and unsent messages survive.
- A reset server at a saved address replaces its row.
- A crash between claiming and saving leaves the saved servers untouched.
- One server offline, one 401, one slow: the others keep working in each case.
- Same chat id on two servers: no clash in the Deck, drafts or chat cache.
- Remove one server: only its files and Keychain entry are gone, including after a crash mid-wipe.
- A background check with one failing server still reports the other's alerts, and a tap opens the right chat.
- Demo mode has a two-server fixture for screenshots.
- On the real phone, against the Mac and VPS: a Claude chat on each at the same time, each using its own account. This is a live agent prompt, so it needs Zain's OK.

## Their known bugs to avoid

- T3 keeps all tokens in one secure-store value. Here each has its own entry, so one bad write can't lose every server.
- Forgetting a server must clear its cache, as T3 does at `environment-cache-store.ts:237`.
