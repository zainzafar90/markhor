import type { ReactElement } from "react";

import { useNow } from "../../conversations/use-now.ts";
import type { PrConversation } from "../../contract/git/pull-request-conversation-contract.ts";
import type { PrHeader } from "../../contract/git/pull-request-detail-contract.ts";
import type { PrSection } from "../../contract/git/pull-request-facts-contract.ts";
import { PrBody } from "../thread/pr-comment-view.tsx";
import { PrCommentForm } from "../thread/pr-comment-form.tsx";
import { PrReactionBar } from "../reaction/pr-reaction-bar.tsx";
import { SectionFailure } from "./pr-notices.tsx";
import { PrTimelineView } from "./pr-timeline-view.tsx";

export function PrOverview(props: {
  header: PrHeader;
  conversation: PrSection<PrConversation>;
  envLabel: string;
}): ReactElement {
  const { header, conversation } = props;
  const now = useNow();

  return (
    <div className="pr-overview">
      {header.body.trim() === "" ? (
        <p className="panel-muted">No description.</p>
      ) : (
        <PrBody slot={`pr-body-${header.number}`} text={header.body} cut={header.body_cut} />
      )}
      {conversation.state === "ready" && (
        <PrReactionBar subject={{ kind: "body" }} reactions={conversation.data.body_reactions} />
      )}
      <h3 className="label">Conversation</h3>
      {conversation.state === "ready" ? (
        <PrTimelineView conversation={conversation.data} url={header.url} now={now} />
      ) : (
        <SectionFailure
          label="Review threads"
          failure={conversation.data}
          envLabel={props.envLabel}
        />
      )}
      <PrCommentForm />
    </div>
  );
}
