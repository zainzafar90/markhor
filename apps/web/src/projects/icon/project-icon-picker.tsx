import { useId, useState, type ReactElement } from "react";
import { useQueryClient } from "@tanstack/react-query";

import { failureMessage } from "../../api/markhor-api.ts";
import type { AppSession } from "../../app/app-session.ts";
import {
  choiceOf,
  draftOf,
  emojiProblem,
  pathProblem,
  type IconDraft,
} from "./project-icon-rules.ts";
import { useProjectIconChoice, projectIconsKey } from "./use-project-icon-choices.ts";
import "./project-icon.css";

type Saved =
  | { kind: "idle" }
  | { kind: "saving" }
  | { kind: "saved" }
  | { kind: "failed"; message: string };

function problemOf(draft: IconDraft): string | null {
  if (draft.emoji.trim() !== "") {
    return emojiProblem(draft.emoji);
  }

  return draft.path.trim() === "" ? null : pathProblem(draft.path);
}

/* its own save; the project form is separate */
export function ProjectIconPicker(props: { session: AppSession; projectId: string }): ReactElement {
  const { session, projectId } = props;
  const emojiId = useId();
  const pathId = useId();
  const client = useQueryClient();
  const current = useProjectIconChoice(session, projectId);
  const [edited, setEdited] = useState<IconDraft | null>(null);
  const [saved, setSaved] = useState<Saved>({ kind: "idle" });
  const draft = edited ?? draftOf(current);
  const problem = problemOf(draft);
  const saving = saved.kind === "saving";

  async function save(): Promise<void> {
    if (saving) {
      return;
    }

    setSaved({ kind: "saving" });

    const result = await session.api.setProjectIcon(projectId, choiceOf(draft));

    if (result.kind !== "ok") {
      setSaved({ kind: "failed", message: failureMessage(result, session.reportUnauthorized) });
      return;
    }

    await client.invalidateQueries({ queryKey: projectIconsKey(session.environment.key) });
    await client.invalidateQueries({
      queryKey: ["project-icon", session.environment.key, projectId],
    });
    setEdited(null);
    setSaved({ kind: "saved" });
  }

  return (
    <fieldset
      className="reference-editor project-icon-picker"
      disabled={saving}
      onKeyDown={(event) => {
        /* Enter saves the icon, not the project form */
        if (event.key === "Enter" && event.target instanceof HTMLInputElement) {
          event.preventDefault();

          if (problem === null) {
            void save();
          }
        }
      }}
    >
      <legend>Icon</legend>
      <p className="form-hint">
        Shown beside the project in the sidebar. Pick an emoji, or name a small image in the
        project, like <code>public/logo.png</code>. Leave both empty for the folder icon.
      </p>
      <div className="project-icon-fields">
        <div className="form-field project-icon-emoji">
          <label htmlFor={emojiId}>Emoji</label>
          <input
            id={emojiId}
            value={draft.emoji}
            autoComplete="off"
            onChange={(event) => setEdited({ ...draft, emoji: event.target.value })}
          />
        </div>
        <div className="form-field project-icon-path">
          <label htmlFor={pathId}>Image in the project</label>
          <input
            id={pathId}
            placeholder="public/logo.png"
            value={draft.path}
            autoComplete="off"
            spellCheck={false}
            onChange={(event) => setEdited({ ...draft, path: event.target.value })}
          />
        </div>
        <button
          type="button"
          className="button small"
          disabled={problem !== null || saving}
          onClick={() => void save()}
        >
          {saving ? "Saving…" : "Save icon"}
        </button>
      </div>
      {problem !== null && <p className="form-error">{problem}</p>}
      {saved.kind === "failed" && (
        <p className="form-error" role="alert">
          {saved.message}
        </p>
      )}
      {saved.kind === "saved" && <p className="form-hint">Saved</p>}
    </fieldset>
  );
}
