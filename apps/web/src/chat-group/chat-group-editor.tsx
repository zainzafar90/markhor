import type { ReactElement } from "react";

import {
  MAX_GROUP_TARGETS,
  MIN_GROUP_TARGETS,
} from "../contract/conversation/chat-group-request-contract.ts";
import { ChatGroupBaseField } from "./chat-group-base.tsx";
import { targetLabels } from "./chat-group-labels.ts";
import { targetKey } from "./chat-group-target.ts";
import { runAtOnceText } from "./chat-group-spend.ts";
import { ChatGroupSpendLine } from "./chat-group-spend-line.tsx";
import { ChatGroupTargetRow } from "./chat-group-target-row.tsx";
import type { ChatGroup } from "./use-chat-group.ts";
import "../styles/chat-group-composer.css";

export function ChatGroupEditor(props: { chatGroup: ChatGroup }): ReactElement | null {
  const { chatGroup } = props;
  const { first } = chatGroup;
  const labels = targetLabels(chatGroup.targets);
  const seated = chatGroup.open === "in";
  const offset = seated ? 1 : 0;

  if (first === null) {
    return null;
  }

  return (
    <section className="chat-group-strip" aria-label="Compare agents">
      <header className="chat-group-head">
        <h2 className="chat-group-heading">Compare</h2>
        <span className="chat-group-count">{runAtOnceText(chatGroup.targets.length)}</span>
        <button type="button" className="chat-group-link chat-group-stop" onClick={chatGroup.stop}>
          Use one model
        </button>
      </header>
      <ul className="chat-group-rows">
        {seated && (
          <ChatGroupTargetRow
            label={`${labels[0]} (this chat)`}
            target={first.target}
            onAgent={null}
            onModel={first.chooseModel}
            onEffort={first.chooseEffort}
            onRemove={chatGroup.others.length >= MIN_GROUP_TARGETS ? chatGroup.leaveOpen : null}
          />
        )}
        {chatGroup.others.map((target, index) => (
          <ChatGroupTargetRow
            key={index}
            label={labels[index + offset] ?? targetKey(target)}
            target={target}
            onAgent={(next) => chatGroup.replace(index, next)}
            onModel={(model) =>
              chatGroup.change(index, { model: model === "default" ? null : model, effort: null })
            }
            onEffort={(effort) =>
              chatGroup.change(index, { effort: effort === "default" ? null : effort })
            }
            onRemove={() => chatGroup.remove(index)}
          />
        ))}
      </ul>
      {!seated && (
        <button type="button" className="chat-group-link" onClick={chatGroup.joinOpen}>
          Include this chat
        </button>
      )}
      <button
        type="button"
        className="chat-group-link"
        disabled={chatGroup.targets.length >= MAX_GROUP_TARGETS}
        onClick={chatGroup.addPartner}
      >
        Add agent
      </button>
      {chatGroup.check.kind === "blocked" && chatGroup.check.because !== null && (
        <p className="chat-group-because">{chatGroup.check.because}</p>
      )}
      {chatGroup.check.kind === "ok" && chatGroup.check.placement === "worktree" && (
        <ChatGroupBaseField base={chatGroup.base} />
      )}
      <ChatGroupSpendLine
        targets={chatGroup.targets}
        open={chatGroup.open}
        projectId={chatGroup.projectId}
        placement={chatGroup.check.kind === "ok" ? chatGroup.check.placement : null}
      />
    </section>
  );
}
