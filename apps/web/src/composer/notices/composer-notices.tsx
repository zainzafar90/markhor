import type { ReactElement } from "react";

import { SteerNotice } from "../../steer/steer-notice.tsx";
import type { useComposerSubmit } from "../use-composer-submit.ts";

/* what the composer says under the input */
export function ComposerNotices(props: {
  submit: ReturnType<typeof useComposerSubmit>;
  error: string | null;
  status: string | null;
}): ReactElement {
  const { submit } = props;

  return (
    <>
      <SteerNotice
        state={submit.steer.state}
        onSendAsNew={submit.sendAsNew}
        onDismiss={submit.steer.clear}
      />
      {props.error !== null && (
        <p role="alert" className="message-error composer-error">
          {props.error}
        </p>
      )}
      <p role="status" className="composer-notice">
        {props.status}
      </p>
    </>
  );
}

/* sits right under the attachment strip */
export function WaitNotice(props: { waiting: string | null; status: string | null }): ReactElement {
  return (
    <p role="status" className="composer-notice composer-wait">
      {props.status === null ? props.waiting : null}
    </p>
  );
}
