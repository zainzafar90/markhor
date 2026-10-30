# Wave 6: Sharing

2026-10-26. Behaviour spec. Sources: T3 Code @e9d61252, Zeron @4443e6b, Markhor main @17d6416.

## Goal
Show a chat to someone else: a teammate, a bug report, a blog post. First as a file (Markdown or a single HTML page)
that Zain sends himself, with secrets hidden and a preview of exactly what leaves. Later, if Zain agrees, as a
read-only link that expires. Nobody gets to drive Zain's agents.

## Behaviours

B1 (Must). "Share…" in the chat header menu and the palette opens a dialog with:
- Range: whole chat, or from a turn to a turn ("Share from here" on a turn presets it).
- Include: tool steps as one line each (on), tool output (off), thinking (off), images (off), bookmarks (off).
- Format: Markdown, or one self-contained HTML file using the current theme.
- A live preview of the exact output, and its size.
Source: T3 has no export ("T3 Code does not currently have a whole-thread export command",
`t3code/docs/user/thread-migration.md:41`). Zeron has no chat sharing at all (only PR links and images,
`comet/crates/ui/src/pull_request_detail.rs:727`).

B2 (Must). Every exported text passes a redaction step before the preview: values that look like tokens, keys,
passwords and bearer headers become `[redacted]`, and the user's home path becomes `~`. The preview header says
"7 values hidden" and highlights them. Redaction can't be turned off in wave 6.
Source: Markhor already redacts credentials in agent stderr and git output (`crates/contract/src/stderr-redact.rs:1-25`,
`crates/server/src/git/git-redact.rs`). T3 guest links show everything: "Anything the agent read or printed can
show… Share only threads you are comfortable showing." (`t3code/docs/user/guest-links.md:34-35`).

B3 (Must). Output goes out only by an explicit user action: Copy, Download, or on the phone the system share sheet.
The server builds the text; nothing is uploaded anywhere.

B4 (Must). What an export contains: a title line, agent and model per turn, local time per message, user messages,
replies as Markdown, and tool lines ("Ran `pnpm test` · exit 1"). It never contains: hidden (rewound) turns, queued
or cancelled messages, approval decisions, file paths outside the chat's folder, or Markhor ids and tokens.
Source: Markhor rewound turns stay in the journal but are hidden (wave 3 rewind B3).

B5 (Must). Exports are reproducible: the same chat, options and redaction rules give byte-identical output, so a
user can diff two exports.

B6 (Should). Read-only share link. Only after Zain's OK (it is a new kind of access):
- A snapshot, not live: the chosen range as of now, rendered like the HTML export.
- Served by the chat's own server at `/share/<id>` with the secret after `#`, so it never reaches logs.
- Expires after 24 h by default (choices: 1 h, 24 h, 7 days); "Stop sharing" revokes at once; a list of active links
  per chat shows views and expiry.
- Reachable only where that server is reachable (Zain's tailnet) unless Zain opts into public exposure (open question).
- The link token can only read that one snapshot; it can never call `/v1`.
Source: T3 guest links: 24 h TTL, HMAC tokens, revoke on stop or archive, last 600 rows or 20 user turns
(`t3code/packages/contracts/src/guestShare.ts:18`; `t3code/apps/server/src/guest/GuestShareService.ts:71-72,222-226`),
hosted on the owner's T3 Connect tunnel (`GuestShareService.ts:322-347`).

B7 (Later). Live guest view, guest messages waiting for the owner's Send (T3, `guest-links.md:19-32`), sharing a
diff, and posting to a gist.

## Markhor today
- No export, share or public route (grep of `crates/server/src/http` and `apps/web/src` for share and export: only
  unrelated hits). Blocks, blobs and turn diffs are all server-side and readable through `/v1` with a device token.
- Redaction helpers exist for stderr and git (B2). Auth has two caller kinds, the master token and revocable device
  tokens (`crates/server/src/access/access-auth.rs:16-20`). A share token would be a third.

## Edge cases
- Phone: the dialog is a sheet; Share opens the OS share sheet with the file; the preview scrolls.
- Large chats: 10,000 blocks render in pages; the preview shows the first 200 turns and the total size.
- Images: when included, they are embedded in the HTML file (capped at 20 MiB total) and listed as links in Markdown.
- A chat forked or continued from another: the seam row is a plain line ("Forked from …"), no link.
- Moved chats: export works on the chat's current machine; the archived source can export its own copy.
- Redaction misses (a secret with no telltale shape): the preview is the safeguard; the dialog says "Check the
  preview; redaction is best effort".
- Share link (B6): the server sleeping (Mac) makes the link fail; the page says so. Expiry is checked on every view.
- Two devices: a share link created on one device is listed on the other.

## Performance budget (S55)
| What | Target | How measured |
| --- | --- | --- |
| Preview of a 1,000-turn chat | p95 ≤ 500 ms | S55, seeded journal |
| Full export of a 10,000-block chat, text only | ≤ 1.5 s, ≤ 5 MiB | S55 |
| Redaction of 1 MiB of text | ≤ 50 ms | S55 micro-bench |
| Cost when unused | 0 (lazy dialog chunk ≤ 20 KiB gzip) | bundle report |

## Their bugs to avoid
- T3 guest links show anything the agent read or printed, with no redaction (`guest-links.md:34-35`). Lesson: B2.
- T3's link needs a cloud tunnel and a beta flag (`t3code/docs/user/guest-links.md`). Lesson: a file first, no
  third party.
- Zeron's architecture makes sharing impossible: chat rooms are owner-only forever after first join
  (`comet/edge/src/chat-room.ts:106-112`). Lesson: keep the export separate from the sync path.

## Left out on purpose
Teams, orgs, invites and accounts for other people (Zeron's WorkOS orgs, `comet/edge/src/auth.ts:1-30`); a hosted
share service; letting a guest send to the agent.

## Hard constraints
- B1 to B5 add no auth path and no network call. B6 adds a token kind and a public route: Zain's OK before building
  (AGENTS.md: no auth or security change without it).
- Redaction always runs; the preview is the exact bytes that leave.
- The export request and reply are contract changes for the integrator. Files named `share-*`, under 200 lines.

## Acceptance checklist
- [ ] Markdown and HTML exports of the same chat match the preview byte for byte (B1, B3, B5).
- [ ] A seeded `sk-…`, `ghp_…` and `Authorization: Bearer …` are redacted and counted (B2).
- [ ] Rewound turns, queued messages and approvals never appear (B4).
- [ ] The phone share sheet receives the file (B3).
- [ ] (B6, if approved) an expired or revoked link returns 404; the token can't read `/v1`.

## Not verified
- Web Share API with files in iOS Safari and in the desktop WKWebView.
- How good the existing redaction rules are on real transcripts; no corpus was run.
