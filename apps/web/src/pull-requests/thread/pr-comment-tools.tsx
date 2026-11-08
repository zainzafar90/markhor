import { useState, type ReactElement } from "react";

import type { PrComment } from "../../contract/git/pull-request-conversation-contract.ts";
import { usePrScope } from "../pane/pr-scope.ts";
import {
  canEditComment,
  commentEditWrite,
  editText,
  likeWrite,
} from "../write/pr-comment-edit-model.ts";
import { usePrWriter } from "../write/pr-write-state.ts";
import "../../styles/pr-comment.css";

/* the host's yes decides if edit shows */
export function PrCommentTools(props: { comment: PrComment }): ReactElement {
  const { comment } = props;
  const scope = usePrScope();
  const writer = usePrWriter();
  const [liked, setLiked] = useState(false);
  const [editing, setEditing] = useState(false);
  const [typed, setTyped] = useState<string | null>(null);
  const text = editText(typed, comment);
  const sending = writer.state.kind === "sending";
  const locked = sending || !scope.online;
  const change = commentEditWrite(comment, text);

  async function like(): Promise<void> {
    setLiked(await writer.send(likeWrite(comment), scope.head));
  }

  async function save(): Promise<void> {
    if (change === null || !(await writer.send(change, scope.head))) {
      return;
    }

    setTyped(null);
    setEditing(false);
  }

  return (
    <div className="pr-comment-tools">
      <div className="pr-thread-buttons">
        <button
          type="button"
          className="button small"
          aria-pressed={liked}
          disabled={locked || liked}
          onClick={() => void like()}
        >
          {liked ? "Liked" : "Like"}
        </button>
        {canEditComment(comment) && !editing && (
          <button
            type="button"
            className="button small"
            disabled={locked}
            onClick={() => setEditing(true)}
          >
            Edit
          </button>
        )}
      </div>
      {editing && (
        <div className="pr-box">
          <textarea
            className="pr-box-input"
            aria-label="Edit the comment"
            value={text}
            disabled={locked}
            onChange={(event) => setTyped(event.target.value)}
          />
          <div className="pr-thread-buttons">
            <button
              type="button"
              className="button small primary"
              disabled={locked || change === null}
              onClick={() => void save()}
            >
              {sending ? "Saving…" : "Save"}
            </button>
            <button
              type="button"
              className="button small"
              disabled={sending}
              onClick={() => {
                setTyped(null);
                setEditing(false);
              }}
            >
              Cancel
            </button>
          </div>
        </div>
      )}
      {writer.state.kind === "failed" && (
        <p className="pr-failure" role="alert">
          {writer.state.message}
        </p>
      )}
    </div>
  );
}
