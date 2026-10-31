import { useQuery } from "@tanstack/react-query";
import { useId, type ReactElement } from "react";

import { apiValue } from "../api/api-value.ts";
import type { AppSession } from "../app/app-session.ts";
import { turnPreviewKey } from "../environments/env-query-keys.ts";
import { sessionFor, useEnvironments } from "../environments/environments-context.tsx";
import { SelectField } from "../ui/select-field.tsx";
import type { TurnChoice } from "./share-turn-choices.ts";

function TurnPrompt(props: {
  session: AppSession;
  conversationId: string;
  ordinal: number;
  id: string;
}): ReactElement {
  const { session, conversationId, ordinal } = props;
  const preview = useQuery({
    queryKey: turnPreviewKey(session.environment.key, conversationId, ordinal),
    queryFn: () => apiValue(session, session.api.turnPreview(conversationId, ordinal)),
    retry: false,
  });

  return (
    <p className="share-note" id={props.id} role="status">
      {preview.isPending && "Loading message…"}
      {preview.isError && `Message preview failed: ${preview.error.message}`}
      {preview.data && (preview.data.prompt || "No message text")}
    </p>
  );
}

export function ShareTurnSelect(props: {
  envKey: string;
  conversationId: string;
  label: string;
  open: string;
  value: number | null;
  choices: readonly TurnChoice[];
  onPick(ordinal: number | null): void;
}): ReactElement {
  const id = useId();
  const session = sessionFor(useEnvironments(), props.envKey);
  const known = props.choices.some((choice) => choice.ordinal === props.value);
  const previewId = `${id}-preview`;
  const showPreview = props.value !== null && session !== null;

  return (
    <div className="form-field">
      <label htmlFor={id}>{props.label}</label>
      <SelectField
        id={id}
        label={props.label}
        describedBy={showPreview ? previewId : undefined}
        value={props.value === null ? "" : String(props.value)}
        choices={[
          { value: "", label: props.open },
          ...(props.value !== null && !known
            ? [{ value: String(props.value), label: "This turn" }]
            : []),
          ...props.choices.map((choice) => ({
            value: String(choice.ordinal),
            label: choice.label,
          })),
        ]}
        onChange={(value) => props.onPick(value === "" ? null : Number(value))}
      />
      {props.value !== null && session !== null && (
        <TurnPrompt
          session={session}
          conversationId={props.conversationId}
          ordinal={props.value}
          id={previewId}
        />
      )}
    </div>
  );
}
