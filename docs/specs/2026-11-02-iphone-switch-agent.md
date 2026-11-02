# iPhone: switch a chat to another agent

Status: draft for Zain, 2026-11-02. Adds the web's agent switch to Chat settings on the iPhone.

## Why

Chat settings on the iPhone lists only the models of the chat's own agent. Zain expected OpenAI and OpenCode there and read their absence as a bug. The server and web already move a chat to another agent. The iPhone never got this.

## References

Read 2026-11-02. T3 at `65731f986b`, Zeron at `4443e6b`.

| | T3 | Zeron | Markhor web | Taken |
|---|---|---|---|---|
| Where | One picker grouped by provider, in thread settings (`ThreadComposer.tsx:641`) | Switch inside the chat (`client.rs:919`) | Agent menu in the composer (`handoff-agent-menu.tsx`) | Chat settings, which Zain already opened for this |
| Started chat | Other providers show when its session can hand over (`thread-provider-switching.ts`) | Allowed, with a version check | Allowed | Allowed |
| While running | Decided per message (`switch_provider`) | Not read | Blocked: "Wait for the turn to end, or Stop it" | Same as web |
| Undo | Not read | Not read | Picking the old agent undoes it until the next message | Same as web |

## Goals

- From Chat settings, move a chat to another agent this server offers, and pick that agent's model.
- The chat keeps its history. The new agent takes over on the next message, as on the web.
- With one agent on the server, the sheet looks as it does today.

## Non-goals

- Android. It has no Chat settings model list yet. Gets a debt row.
- ACP agents, picking an account, and "Same agent, fresh session".
- The handoff brief view. The transcript already shows the handoff row.
- The real name behind "Agent default". That needs the server to ask Claude, so it is a separate server change.

## Behaviour

**A1. Agent list.** Above the models, an Agent panel lists the server's agents, each with its mark and name, and a check on the chat's current agent. It shows only with two or more agents. A chat on an ACP agent shows no panel.

**A2. Picking an agent.** Tapping an agent changes the model list below to that agent's models. The saved list shows at once and the fetch replaces it. Nothing moves yet. Reasoning, Permission and Plan rows stay on the chat's current agent's values, shown read-only while another agent is picked, because the server decides how they carry over.

**A3. Done.** With another agent picked, Done calls `POST /v1/conversations/{id}/agent` with `harness`, `model` (left out for the agent's default), `fresh: false` and `last_ordinal`. Other edits made in the sheet are dropped, since they belong to the old agent. The sheet then closes, and the chat header, composer and settings show the new agent. Cancel changes nothing.

**A4. When it cannot switch.** Offline, running, or awaiting an answer: agent rows are disabled and one line gives the web's reason, "Wait for the turn to end, or Stop it" or the offline text. Model changes for the current agent keep working as today.

**A5. Failures.** The server's message shows in the sheet, which stays open. `switch_stale` and `switch_running` also refresh the chat. The server never lowers safety by itself into a riskier mode, and refuses when an agent has no mode as safe, so the phone copies no such rule.

**A6. Undo.** While a switch is pending, meaning no message has been sent since, the old agent's row reads "Undo the switch". Picking it and tapping Done sends the old agent and model, as on the web.

**A7. Mode changes.** When the server lowers a permission or drops Plan, the reply's `mode_note` shows once as the app's notice.

**A8. Default label.** The "Default" badge is dropped from the "Agent default" row, which says the same thing twice.

## Shape of the build

- Core: `switch_agent(chat, agent, model)` on the chat handle. It reads `last_ordinal` from the chat's blocks, posts, then updates the chat's settings and agent from the reply and refreshes. `pending_switch(chat)` reads `GET /v1/conversations/{id}/handoff` for A6.
- Models for another agent reuse `new_chat_models` and `saved_new_chat_models`.
- iOS: a new `ChatSettingsAgents` view, and `ChatSettingsDraft` gains the picked agent and its models. `Done` chooses between switch and the existing settings change.
- Demo mode switches locally, with a fixture for screenshots.

## Security

The route is the server's, with the chat's own pairing. No token or brief text is logged. The server stays the only judge of what is safe.

## Tests that must exist

- Core: the request carries harness, model and `last_ordinal`; a default model is left out.
- Core: a reply updates agent, model, effort, permission and plan.
- Core: `switch_stale` and `switch_running` reach the app with the server's message and refresh the chat.
- Core against the real server with fake agents: a chat switches, the next message runs on the new agent, and undo works.
- iOS self test: which rows show and how Done decides between switch and change.
- Screens from a real screenshot, each rated, in light and dark.
- On the real phone, with Zain's OK for a live prompt: a Claude chat moved to Codex answers with its history.

## Calls I made

- The switch happens on Done, not on tap, because it moves the chat and Cancel should mean something. The web switches on tap.
- Other edits in the sheet are dropped on a switch, rather than guessed onto the new agent.
- Two panels, agents then models, rather than T3's single grouped list. Each agent's list is fetched only when picked, which keeps it light on slow internet.

## Not verified

Server behaviour was read, not run, for this phone flow. How the VPS's agents behave is unknown: it may offer only Claude, and then the panel will not show there.
