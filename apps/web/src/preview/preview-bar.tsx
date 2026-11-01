import {
  useRef,
  useState,
  type FormEvent,
  type KeyboardEvent,
  type ReactElement,
  type ReactNode,
} from "react";

import { ArrowIcon, ExternalIcon, RefreshIcon } from "../art/arrow-icons.tsx";
import { Tooltip } from "../ui/tooltip.tsx";

function BarButton(props: {
  label: string;
  disabled?: boolean;
  onClick(): void;
  children: ReactNode;
}): ReactElement {
  return (
    <Tooltip label={props.label} prefer="below">
      <button
        type="button"
        className="icon-button"
        aria-label={props.label}
        disabled={props.disabled}
        onClick={props.onClick}
      >
        {props.children}
      </button>
    </Tooltip>
  );
}

export function PreviewBar(props: {
  address: string;
  loading: boolean;
  running: boolean;
  phone: boolean;
  canBack: boolean;
  canForward: boolean;
  onBack(): void;
  onForward(): void;
  onGo(address: string): string | null;
  onReload(): void;
  onOpenInTab(): void;
  more: ReactNode;
}): ReactElement {
  const input = useRef<HTMLInputElement>(null);
  const [draft, setDraft] = useState<string | null>(null);
  const [problem, setProblem] = useState<string | null>(null);

  function submit(event: FormEvent): void {
    event.preventDefault();

    const reason = props.onGo(draft ?? props.address);

    setProblem(reason);

    if (reason === null) {
      input.current?.blur();
    }
  }

  function onKeyDown(event: KeyboardEvent): void {
    if (event.key === "Escape") {
      event.stopPropagation();
      setProblem(null);
      input.current?.blur();
    }
  }

  return (
    <>
      <form className="preview-bar" onSubmit={submit}>
        <BarButton label="Back" disabled={!props.canBack} onClick={props.onBack}>
          <ArrowIcon to="left" size={14} />
        </BarButton>
        <BarButton label="Forward" disabled={!props.canForward} onClick={props.onForward}>
          <ArrowIcon to="right" size={14} />
        </BarButton>
        <BarButton label="Reload" disabled={!props.running} onClick={props.onReload}>
          <RefreshIcon size={14} />
        </BarButton>
        <div className="preview-address">
          <input
            ref={input}
            className="preview-address-input"
            type="text"
            inputMode="url"
            enterKeyHint="go"
            autoCapitalize="off"
            autoCorrect="off"
            spellCheck={false}
            aria-label="Address"
            aria-invalid={problem !== null}
            placeholder="Port, path or address"
            value={draft ?? props.address}
            onChange={(event) => setDraft(event.target.value)}
            onFocus={(event) => {
              setDraft(props.address);
              event.target.select();
            }}
            onBlur={() => setDraft(null)}
            onKeyDown={onKeyDown}
          />
          {props.running && draft === null && (
            <button
              type="button"
              className="icon-button preview-open-tab"
              aria-label={props.phone ? "Open in Safari" : "Open in new tab"}
              title={props.phone ? "Open in Safari" : "Open in new tab"}
              onClick={props.onOpenInTab}
            >
              <ExternalIcon size={13} />
            </button>
          )}
        </div>
        {props.more}
        <span className="preview-progress" data-loading={props.loading} aria-hidden="true" />
      </form>
      {problem && (
        <p className="preview-problem" role="alert">
          {problem}
        </p>
      )}
    </>
  );
}
