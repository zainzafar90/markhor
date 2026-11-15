# Markhor glossary

Markhor runs coding agents on a Mac or a server and lets paired browsers and phones drive them. This file fixes the words. Where the UI and the code use different words, both are listed.

## Language

### Work

**Project**:
A folder on a server that chats work in, with a name, a default agent and optional read-only reference folders.
Code: `Project`, `project_id`.

**Chat**:
One conversation with one agent, kept as an ordered list of blocks. The UI says "chat"; the contract and the database say `conversation`.
Code: `conversation`, `ConversationId`, `conversation_id`.
_Avoid_: thread, session, conversation in UI text

**Message**:
What the user types and sends. It is stored as a `user_text` block and carries a command ID.
_Avoid_: prompt, request

**Block**:
One item in a chat transcript: `user_text`, `assistant_text`, `reasoning`, `tool` or `run_status`. Blocks have a gapless `ordinal` and are the unit the UI pages by.
_Avoid_: entry, row, bubble

**Turn**:
One user message and the agent work it starts. Rewind counts in turns. The server record of that work is a run.
_Avoid_: using turn and run for the same record in server code

**Run**:
The server's record of one agent turn, with a `run_id`, from dispatch to a single end status: completed, failed or interrupted.
Code: `Run*` events, `run_id`.

**Plan**:
Three things share this word. Keep "plan" for the card an agent proposes and the user can implement. Call the toggle "plan mode" (`PlanMode`). Call the agent's checklist the "todo list" (`TodoSnapshot`), even though the UI titles it "Plan".
_Avoid_: plan for a todo list

### Sending

**Send**:
Submitting a message so the server stores it before anything runs. A send is safe to repeat with the same command ID.
Code: `SubmitCommand`, `POST .../commands`.

**Command ID**:
A UUID the client makes when it first sends a message and reuses on every retry. The server stores one command per ID and replays the first answer.
Code: `command_id`, `CommandId`.
_Avoid_: message ID, request ID

**Intake**:
The step where the server accepts a command and writes its receipt and journal event in one transaction. A send is accepted only after that commits.
Code: `command::submit`, `Receipt`.

**Queue**:
The ordered list of commands waiting to run in one chat. It drains only after a run completes, and any other end pauses it until the user resumes it.
Code: `queue`, `queue_next`, `QueuePaused`.
_Avoid_: backlog, inbox

**Follow-up**:
A message sent while a run is active. It joins the queue; the composer reads "Queue a follow-up…". This is a queued message, not a separate kind.
_Avoid_: pending message

**Steer**:
A message delivered into the run already in progress instead of waiting for the next one. Only some agents support it. The UI also calls the action on a queued message "Send now".
Code: `CommandKind::Steer`, `Steering`, `Delivered`.
_Avoid_: interrupt (that ends the run)

**Interrupt**:
A command that stops the active run. The UI button is "Stop".
Code: `CommandKind::Interrupt`, `RunEndStatus::Interrupted`.
_Avoid_: abort, kill

**Outcome unknown**:
The state of a command when the agent may or may not have started it and the server holds no proof. It is never re-sent on its own. Code name: `dispatch_unknown`.
Code: `CommandStatus::DispatchUnknown`, `RunDispatchUnknown`.
_Avoid_: unconfirmed (client-side retry state only), failed

**Reconcile**:
Asking the agent's own history what happened to an unknown-outcome run, then recording the answer (not started, completed, interrupted or still unknown).
Code: `Reconciled`, `RunReconciled`.

**Mark done**:
The user's resolution of an unknown outcome that says the run did happen. The other resolutions are Cancel and Send again.
Code: `ResolveAction::MarkDone`.

**Send again**:
Sending the same text as a new command after an unknown outcome or a failed run. The new ID is derived from the original, so repeating it returns the same command.
Code: `send-again`, `markhor-send-again`, `markhor-retry-failed`.
_Avoid_: resend, retry (for the user-facing action)

### Agents

**Agent**:
The coding tool a chat talks to, such as Claude Code or Codex. A chat has one agent at a time. The UI says "agent"; the code says `harness`.
Code: `Harness`: `claude`, `codex`, `opencode`, `pi`, `cursor`, `acp`, `fake`.
_Avoid_: bot, assistant, provider

**Harness**:
The code name for which agent a chat uses. Use it in code and the contract only.

**Adapter**:
The server code that starts an agent's CLI and turns its output into Markhor events. One adapter per harness, in `crates/adapter-*`.
_Avoid_: driver, plugin, connector

**Model**:
The agent's model name for a chat or a single send, for example a Claude or GPT model. `null` in a command means the chat default.
Code: `model`, `settings.model`.

**Switch agent**:
Changing a chat's agent, model or account mid-chat. The next run starts with a brief of the earlier chat when the native session cannot carry over. The UI says "Switch agent"; the code says `handoff`.
Code: `handoff`, `AgentSwitched`, `run.handoff`.
_Avoid_: handoff in UI text, transfer (that moves a chat between servers)

**Native session**:
The agent's own saved conversation, named by `native_session_id`. Markhor resumes it each run and never owns its contents.
_Avoid_: session alone (it also means a login or a grant)

**Warm chat**:
A chat whose agent process stays parked after a turn so the next send starts fast. A server setting caps how many (two, five or unlimited).
Code: `warm`, `Parking`, `WarmCap`.

### Asks

**Approval**:
A request from an agent to run a command or edit files that waits for an allow or deny. Statuses: pending, allowed, allowed for session, denied, expired.
Code: `approval`, `ApprovalStatus`, `RunApprovalRequested`.
_Avoid_: permission (that is the mode setting)

**Question**:
A multiple-choice or free-text question an agent asks the user, answered or skipped.
Code: `question`, `AgentQuestion`.
_Avoid_: prompt

**Needs attention**:
A chat waiting on an approval or question. The summary carries it as `PendingAsk`.

**Permission mode**:
How freely an agent may act: ask, auto accept edits, auto or full access.
Code: `PermissionMode`.

### Places

**Server**:
One running `markhor serve` with one data folder and one journal. The UI says "server"; the contract identifies it by `environment_id`.
Code: `environment`, `EnvironmentId`.
_Avoid_: host, backend, environment in UI text

**Machine**:
The computer a server runs on, as shown next to chats and in the move dialog. In practice one machine has one server.
Code: `Machine::Local`, `Machine::Peer`.
_Avoid_: node, box, host

**Data folder**:
The directory holding a server's database, token, device list and files, `~/.markhor` by default. Only one server may use it.
Code: `data_dir`.

**Journal**:
The append-only list of events in the database, numbered by a gapless `seq`. Every state change is an event, and the UI rebuilds chats from it.
Code: `journal`, `seq`, `journal_generation`.

**Worktree**:
A separate git checkout a chat works in so edits stay off the main folder. Kinds: `folder` (a checkout under `.markhor-worktrees/`) and `branch` (a PR branch with no folder).
Code: `Worktree`, `WorktreeKind`.

**Checkpoint**:
A saved snapshot of a chat's working files at the start and end of a run, kept in the data folder.
Code: `Checkpoint*`, `data_dir/checkpoints`.
_Avoid_: backup, snapshot

**Rewind**:
Folding a chat back to an earlier message, and optionally restoring files from that run's checkpoint. It can be undone.
Code: `RewindRequest`, `ConversationRewound`.
_Avoid_: undo, revert

**Fork**:
A new chat that copies an existing one up to a chosen message. The UI says "Fork from here".
Code: `ConversationForked`.
_Avoid_: branch (git branches are different), duplicate

### Devices and servers together

**Device**:
A browser, phone or hub that has paired with a server and holds its own token. Devices are per server.
Code: `Device`, `device_id`, `DeviceKind`.
_Avoid_: client, session, user

**Owner**:
A device allowed to change devices, make pairing links and install updates. Guests can use the server but not change who may.
Code: `owner`, `is_owner`, `OwnerOnly`.
_Avoid_: admin

**Pairing link**:
A one-time URL, valid 10 minutes, that turns a browser into a device. A link made for one server is refused by another.
Code: `PairClaim`, `pair_url`, `PAIRING_TTL_SECS`.
_Avoid_: invite, pairing code in UI text

**Hub**:
A device capability, and the role of the server that holds the hub token: it drives chat moves between itself and its peers.
Code: `Capability::Hub`, `DeviceKind::Hub`.
_Avoid_: master, coordinator

**Peer**:
Another server that a hub is registered to talk to, by name and token. Peers are listed online, offline or rejected.
Code: `PeerInfo`, `peer_id`, `markhor peer add`.

**Chat move**:
Moving a chat and its files from one machine to another, driven by the hub through states preflight, locked, copied and committed. The source chat is archived and links to the new one. The UI says "Move chat"; the code says `transfer`.
Code: `transfer`, `TransferState`, `MovedIn`, `MovedOut`, `ChatMove`.
_Avoid_: migrate, sync, handoff

### Home screen

**Deck**:
The home view of live chats as cards, capped at six on the web, with shelved chats off it.
Code: `deck` (web only).

**Shelf**:
Where chats wait off the deck: snoozed ones until they return, idle ones past the "Shelve chats after" setting, and on the web ones moved only because the deck was full ("Deck full"). A chat that is running, needs you, is unread, pinned, marked keep on deck, or has an open PR (setting) never shelves. The sidebar "Settled" fold is the same rule.
Code: `snooze`, `Snooze`, `returnAt`, `ShelfRule`, `shelve-rule.ts`.
_Avoid_: backlog, archive (a separate state)

### Updates

**Release**:
A published build, named by `git describe`, that an install can offer as an update.
Code: `update`, `release`.

**Update**:
Installing a newer release in place. It waits until no chat is running and keeps settings, chats and pairings. Only owner devices can start it.
Code: `crates/server/src/update`.
_Avoid_: upgrade
