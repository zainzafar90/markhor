import { useId, useSyncExternalStore, type ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { ConversationMode } from "../contract/conversation-contract.ts";
import { HARNESSES, type Harness } from "../contract/harness-contract.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import { Segmented, type SegmentOption } from "../ui/segmented.tsx";
import { invalidProps, ScheduleField, type FieldProps } from "./schedule-field.tsx";
import type { TargetKind } from "./schedule-form.ts";
import type { LoadedList, ScheduleNames } from "./use-schedule-names.ts";

type TargetProps = FieldProps & { session: AppSession; names: ScheduleNames };

const TARGETS: readonly SegmentOption<TargetKind>[] = [
  { value: "new_chat", label: "New chat each run" },
  { value: "chat", label: "Existing chat" },
];

const MODES: readonly SegmentOption<ConversationMode>[] = [
  { value: "in_folder", label: "In the folder" },
  { value: "worktree", label: "In a worktree" },
];

function asHarness(value: string): Harness | null {
  return HARNESSES.find((harness) => harness === value) ?? null;
}

function listNote<T>(list: LoadedList<T>, what: string): string | null {
  if (list.kind === "loading") {
    return `Loading ${what}…`;
  }

  return list.kind === "failed" ? `The ${what} didn't load: ${list.message}` : null;
}

function ChatPicker(props: TargetProps): ReactElement {
  const id = useId();
  const { chats } = props.names;
  const error = props.errors["target"];
  const items = chats.kind === "ready" ? chats.items : [];
  const known = items.some((chat) => chat.conversation_id === props.form.conversationId);
  const missing = props.form.conversationId !== "" && !known;
  const note = listNote(chats, "chats");

  return (
    <ScheduleField id={id} label="Chat" error={error ?? note ?? undefined}>
      <select
        id={id}
        value={props.form.conversationId}
        onChange={(event) => props.onChange({ conversationId: event.target.value })}
        {...invalidProps(error, id)}
      >
        <option value="">Choose a chat…</option>
        {missing && <option value={props.form.conversationId}>A chat that isn't loaded</option>}
        {items.map((chat) => (
          <option key={chat.conversation_id} value={chat.conversation_id}>
            {chat.title}
          </option>
        ))}
      </select>
    </ScheduleField>
  );
}

function HarnessPicker(props: TargetProps): ReactElement {
  const id = useId();
  const { environment } = useSyncExternalStore(
    props.session.sync.subscribe,
    props.session.sync.snapshot,
  );
  /* a schedule cannot name an ACP agent yet */
  const enabled: readonly Harness[] = (environment?.harnesses ?? []).filter(
    (harness) => harness !== "acp",
  );
  const chosen = props.form.harness;
  const kept = chosen !== null && !enabled.includes(chosen);

  return (
    <ScheduleField id={id} label="Agent">
      <select
        id={id}
        value={chosen ?? ""}
        onChange={(event) => props.onChange({ harness: asHarness(event.target.value) })}
      >
        <option value="">Server default</option>
        {kept && <option value={chosen}>{HARNESS_LABEL[chosen]}</option>}
        {enabled.map((harness) => (
          <option key={harness} value={harness}>
            {HARNESS_LABEL[harness]}
          </option>
        ))}
      </select>
    </ScheduleField>
  );
}

function TextOption(props: {
  label: string;
  value: string;
  onChange(value: string): void;
}): ReactElement {
  const id = useId();

  return (
    <ScheduleField id={id} label={props.label}>
      <input
        id={id}
        value={props.value}
        placeholder="Default"
        autoComplete="off"
        spellCheck={false}
        onChange={(event) => props.onChange(event.target.value)}
      />
    </ScheduleField>
  );
}

function NewChatFields(props: TargetProps): ReactElement {
  const id = useId();
  const { projects } = props.names;
  const error = props.errors["target"];
  const items = projects.kind === "ready" ? projects.items : [];
  const known = items.some((project) => project.project_id === props.form.projectId);
  const missing = props.form.projectId !== "" && !known;
  const note = listNote(projects, "projects");

  return (
    <>
      <ScheduleField id={id} label="Project" error={error ?? note ?? undefined}>
        <select
          id={id}
          value={props.form.projectId}
          onChange={(event) => props.onChange({ projectId: event.target.value })}
          {...invalidProps(error, id)}
        >
          <option value="">Choose a project…</option>
          {missing && <option value={props.form.projectId}>A project that isn't loaded</option>}
          {items.map((project) => (
            <option key={project.project_id} value={project.project_id}>
              {project.name}
            </option>
          ))}
        </select>
      </ScheduleField>
      <Segmented
        label="Where each chat works"
        options={MODES}
        value={props.form.mode}
        stretch
        onChange={(mode) => props.onChange({ mode })}
      />
      <HarnessPicker {...props} />
      <TextOption
        label="Model (optional)"
        value={props.form.model}
        onChange={(model) => props.onChange({ model })}
      />
      <TextOption
        label="Effort (optional)"
        value={props.form.effort}
        onChange={(effort) => props.onChange({ effort })}
      />
    </>
  );
}

export function ScheduleTargetFields(props: TargetProps): ReactElement {
  return (
    <fieldset className="schedule-group">
      <legend className="schedule-legend">Send to</legend>
      <Segmented
        label="Where the prompt goes"
        options={TARGETS}
        value={props.form.targetKind}
        stretch
        onChange={(targetKind) => props.onChange({ targetKind })}
      />
      {props.form.targetKind === "chat" ? <ChatPicker {...props} /> : <NewChatFields {...props} />}
    </fieldset>
  );
}
