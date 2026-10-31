import { useState, type ReactElement } from "react";

import { useSyncSnapshot } from "../app/app-context.tsx";
import type { Block } from "../contract/run/block-contract.ts";
import { HandoffBriefView } from "./handoff-brief-view.tsx";
import { dividerText } from "./handoff-divider-text.ts";
import "../styles/handoff.css";

type Divider = Extract<Block, { kind: "agent_switch" }>;

export function HandoffDivider(props: { block: Divider }): ReactElement {
  const { environment } = useSyncSnapshot();
  const [open, setOpen] = useState(false);
  const text = dividerText(props.block, environment?.acp_agents ?? []);
  const blobId = text.brief?.blobId ?? null;

  return (
    <div className="handoff-divider" role="note">
      <span className="handoff-divider-title">{text.title}</span>
      {text.brief !== null && (
        <span className="handoff-divider-part">
          {text.brief.label}
          {blobId !== null && (
            <>
              {" · "}
              <button type="button" className="link-button" onClick={() => setOpen(true)}>
                View brief
              </button>
            </>
          )}
        </span>
      )}
      {text.note !== null && <span className="handoff-divider-part">{text.note}</span>}
      {open && blobId !== null && (
        <HandoffBriefView source={{ kind: "blob", blobId }} onClose={() => setOpen(false)} />
      )}
    </div>
  );
}
