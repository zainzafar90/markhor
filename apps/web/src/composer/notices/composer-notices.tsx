import type { ReactElement } from "react";

import { SteerNotice } from "../../steer/steer-notice.tsx";
import { UPLOADS_WAIT } from "../composer-submit-check.ts";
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

/* uploads wait shows on Send only */
export function WaitNotice(props: { waiting: string | null; status: string | null }): ReactElement {
  return (
    <p role="status" className="composer-notice composer-wait">
      {props.status === null && props.waiting !== UPLOADS_WAIT ? props.waiting : null}
    </p>
  );
}
