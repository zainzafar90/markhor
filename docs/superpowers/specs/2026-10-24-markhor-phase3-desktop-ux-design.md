# Markhor phase 3: desktop UX

Status: **approved to build** (roadmap phase 3, 2026-10-24). It adds to the earlier contracts. Every *call* here
is the integrator's.

## Why

Zain wants switching between chats to feel instant, chats that name themselves, agents that can ask him things,
and a decision on GPUI based on numbers, not taste. The phone uses the same web UI, so web gains help it too.

## 1. Fast switching and cold open (web)

- **Keyboard:**
  - ⌘1–⌘9 opens the nth chat in the sidebar;
  - Ctrl+Tab and Ctrl+Shift+Tab cycle through recently used chats;
  - ⌘↑ and ⌘↓ move to the previous or next chat.
  - Shortcuts work while the composer has focus; Ctrl+Tab doesn't type a tab.
- **Warm chats:** keep the viewed chat plus the 4 most recently used ones fully loaded (an LRU). Fully dispose the rest:
  unsubscribe, drop the block index. Today they are never dropped.
- **Preload:** hovering over or focusing a sidebar row for 120 ms starts loading its newest page, at most 2 at once.
  ⌘-digit preloads its target immediately.
- **Instant cold open:**
  - The last newest page of up to 5 recent chats is kept in IndexedDB, together with its `seq` and journal generation.
  - On open, show that snapshot at once, marked stale with a subtle "syncing" state, then replace it with the
    server's page and events.
  - A generation mismatch drops the snapshot.
  - The cache is per server and per token; clearing the token clears it.
- **Code-split** anything not needed for the first paint: search, approvals, recovery, the perf panel.
- New bench gates:
  - **cold open to first painted messages ≤ 400 ms** (cached snapshot);
  - **≤ 800 ms** without a snapshot, on localhost;
  - **switch to a warm chat p95 ≤ 16 ms**;
  - **preloaded switch p95 ≤ 50 ms**.

## 2. Chats name themselves

- When a conversation's title is still the default and its first user message is accepted, the server sets the
  title to that message's first line: trimmed, whitespace collapsed, at most 60 characters on a word boundary.
- New event `conversation.titled { title, source: "auto" | "user" }`, also applied by `markhor rebuild`.
- `POST /v1/conversations/{id}/title { title }` renames (1–120 characters after trimming); a rename by the user is
  never overwritten by the automatic title.
- The web UI renames in place: double-click the title, or the row's context menu.

## 3. Agents can ask, you answer with buttons

- A new adapter event `AdapterEvent::QuestionAsked { native_id, questions }`. Each question is
  `{ id, header, question, options: [{ label, description }], multi_select, allow_other }`.
- `TurnHandle.answers: mpsc::Sender<QuestionAnswer { native_id, answers: [{ question_id, labels, other }] }>`.
- Server: a `questions` table, events `run.question_asked { question_id, questions }` and
  `run.question_answered { question_id, status: answered | expired, answers }`, and
  `POST /v1/questions/{id}/answer { answers }`.
  - **The first answer wins**, the same rules as approvals: 409 `question_answered`, expired when the run ends,
    and the silence watchdog is paused while a question waits.
- Per agent (all real protocols; never fake an answer):
  - **Claude:** an `AskUserQuestion` `can_use_tool` request → allow, with `updatedInput` carrying the answers
    (reference: deesign `claude/control_requests.rs`);
  - **Codex:** `item/tool/requestUserInput` → a reply with the answers in its schema;
  - **OpenCode:** `form.created` → submit the form through its v2 route.
  - A question type we can't map (free text where the agent needs a structure we don't support) is still declined,
    as today.
- Web: a question card with option buttons (one choice, or several with a Submit), an "Other" text field when
  allowed, and the same attention signals as approvals.

## 4. HTTPS over Tailscale

`install.sh --tailscale-https` binds Markhor to `127.0.0.1` and runs
`tailscale serve --bg --https=443 http://127.0.0.1:<port>`. The pairing link becomes `https://<host>.<tailnet>.ts.net/#token=…`.
Without the flag, nothing changes. The docs cover turning it on and its prerequisites (MagicDNS and HTTPS enabled
in the tailnet).

## 5. Polish pass

T3-style conversation flow with Codex-level detail:
- spacing and typography rhythm;
- clear states for queued, running, waiting and done;
- empty and error states;
- focus rings and hover states, consistent in light and dark;
- the phone drawer and composer feel.

Screenshots before and after. No new dependencies.

## 6. GPUI spike (throwaway, measured)

- A separate Cargo workspace in `spikes/gpui-client` (excluded from the main workspace, never shipped).
- A GPUI window that reads one conversation from a running `markhor serve` (the same HTTP API and token) and renders its
  newest 100 blocks of the 50k fixture as Markdown with code, with smooth scrolling and switching between two chats.
- Measured on this Mac against the web numbers:
  - cold start to first paint;
  - warm switch;
  - frame times while scrolling and streaming one chat;
  - resident memory.
- **License audit** (written to `docs/research/2026-10-24-gpui-audit.md`):
  - GPUI's license and its dependency tree's licenses;
  - what Zeron-derived crates in deesign we'd reuse, with their license and notice obligations.
- **Decision rule:** build the GPUI desktop client in a later phase only if it wins **clearly** on something you
  feel: cold start ≥ 3× faster or steady 120 fps where the web drops frames. The phone keeps the web UI either way.
