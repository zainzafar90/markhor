import { useId, useSyncExternalStore, type ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import { ProjectFileGlyph } from "../projects/icon/project-glyph.tsx";
import type { ConversationMode } from "../contract/conversation/conversation-contract.ts";
import {
  acpAgentOfKey,
  agentKeys,
  harnessOfKey,
  keyOfAgent,
  optionLabel,
} from "../harness/harness-choice.ts";
import { HarnessMark } from "../harness/harness-mark.tsx";
import { Segmented, type SegmentOption } from "../ui/segmented.tsx";
import { SelectField } from "../ui/select-field.tsx";
import { ScheduleField, type FieldProps } from "./schedule-field.tsx";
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
      <SelectField
        id={id}
        label="Chat"
        value={props.form.conversationId}
        choices={[
          { value: "", label: "Choose a chat…" },
          ...(missing
            ? [{ value: props.form.conversationId, label: "A chat that isn't loaded" }]
            : []),
          ...items.map((chat) => ({ value: chat.conversation_id, label: chat.title })),
        ]}
        onChange={(value) => props.onChange({ conversationId: value })}
        invalid={Boolean(error)}
        describedBy={error ? `${id}-error` : undefined}
      />
    </ScheduleField>
  );
}

function HarnessPicker(props: TargetProps): ReactElement {
  const id = useId();
  const { environment } = useSyncExternalStore(
    props.session.sync.subscribe,
    props.session.sync.snapshot,
  );
  const acpAgents = environment?.acp_agents ?? [];
  const keys = agentKeys(environment?.harnesses ?? [], acpAgents);
  const { harness, acpAgent } = props.form;
  const chosen = keyOfAgent(harness, acpAgent);
  const choice = (key: string): { value: string; label: string; icon: ReactElement } => ({
    value: key,
    label: optionLabel(key, acpAgents),
    icon: (
      <HarnessMark harness={harnessOfKey(key)} acpAgent={acpAgentOfKey(key)} label="" size={15} />
    ),
  });
  const kept = chosen !== "" && !keys.includes(chosen);

  return (
    <ScheduleField id={id} label="Agent">
      <SelectField
        id={id}
        label="Agent"
        value={chosen}
        choices={[
          { value: "", label: "Server default" },
          ...(kept ? [choice(chosen)] : []),
          ...keys.map(choice),
        ]}
        onChange={(value) =>
          props.onChange({ harness: harnessOfKey(value), acpAgent: acpAgentOfKey(value) })
        }
      />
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
        <SelectField
          id={id}
          label="Project"
          value={props.form.projectId}
          choices={[
            { value: "", label: "Choose a project…" },
            ...(missing
              ? [{ value: props.form.projectId, label: "A project that isn't loaded" }]
              : []),
            ...items.map((project) => ({
              value: project.project_id,
              label: project.name,
              icon: <ProjectFileGlyph projectId={project.project_id} />,
            })),
          ]}
          onChange={(value) => props.onChange({ projectId: value })}
          invalid={Boolean(error)}
          describedBy={error ? `${id}-error` : undefined}
        />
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
