import { useEffect, useRef, type ReactElement } from "react";

import { RefreshIcon } from "../art/arrow-icons.tsx";
import { CloseIcon, Icon } from "../art/icon.tsx";
import { Tooltip } from "../ui/tooltip.tsx";

function FullIcon(props: { full: boolean }): ReactElement {
  return (
    <Icon size={14}>
      <path
        d={
          props.full
            ? "M9 4v5H4M15 4v5h5M9 20v-5H4M15 20v-5h5"
            : "M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5"
        }
      />
    </Icon>
  );
}

function HeadButton(props: {
  label: string;
  onClick(): void;
  pressed?: boolean;
  children: ReactElement;
}): ReactElement {
  return (
    <Tooltip label={props.label} prefer="below">
      <button
        type="button"
        className="icon-button"
        aria-label={props.label}
        aria-pressed={props.pressed}
        onClick={props.onClick}
      >
        {props.children}
      </button>
    </Tooltip>
  );
}

/* label stays: an agent wrote this */
export function PageHead(props: {
  /* opening or switching a page moves focus here */
  focusKey: string;
  title: string;
  full: boolean;
  onReload(): void;
  onToggleFull(): void;
  onClose(): void;
}): ReactElement {
  const head = useRef<HTMLElement>(null);

  useEffect(() => {
    head.current?.focus({ preventScroll: true });
    /* oxlint-disable-next-line react/exhaustive-effect-dependencies -- refocus per page */
  }, [props.focusKey]);

  return (
    <header ref={head} className="page-head" tabIndex={-1}>
      <span className="page-origin">Agent-built page</span>
      <h2 className="page-title" title={props.title}>
        {props.title}
      </h2>
      <HeadButton label="Reload" onClick={props.onReload}>
        <RefreshIcon size={14} />
      </HeadButton>
      <HeadButton
        label={props.full ? "Exit full window" : "Open in full window"}
        pressed={props.full}
        onClick={props.onToggleFull}
      >
        <FullIcon full={props.full} />
      </HeadButton>
      <HeadButton label="Close" onClick={props.onClose}>
        <CloseIcon size={16} />
      </HeadButton>
    </header>
  );
}
