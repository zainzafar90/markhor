import type { ReactElement, ReactNode } from "react";

import { Icon } from "../art/icon.tsx";
import type { CalloutVariant } from "./markdown-tree.ts";

const LABEL: Record<CalloutVariant, string> = {
  note: "Note",
  tip: "Tip",
  important: "Important",
  warning: "Warning",
  caution: "Caution",
};

function VariantIcon(props: { variant: CalloutVariant }): ReactElement {
  switch (props.variant) {
    case "note": {
      return (
        <Icon size={16}>
          <circle cx="12" cy="12" r="9" />
          <path d="M12 11v5M12 8h.01" />
        </Icon>
      );
    }
    case "tip": {
      return (
        <Icon size={16}>
          <path d="M9 18h6M10 21h4M12 3a6 6 0 0 0-3.5 10.9c.6.5 1 1.2 1 2.1h5c0-.9.4-1.6 1-2.1A6 6 0 0 0 12 3z" />
        </Icon>
      );
    }
    case "important": {
      return (
        <Icon size={16}>
          <path d="M4 5h16v11H9l-5 4z" />
          <path d="M12 8v4M12 14h.01" />
        </Icon>
      );
    }
    case "warning": {
      return (
        <Icon size={16}>
          <path d="M12 4l9 16H3z" />
          <path d="M12 10v4M12 17h.01" />
        </Icon>
      );
    }
    case "caution": {
      return (
        <Icon size={16}>
          <path d="M8 3h8l5 5v8l-5 5H8l-5-5V8z" />
          <path d="M12 8v5M12 16h.01" />
        </Icon>
      );
    }
  }
}

/* children arrive rendered, so this file never imports the block view */
export function CalloutView(props: { variant: CalloutVariant; children: ReactNode }): ReactElement {
  const { variant } = props;

  return (
    <aside className={`md-callout md-callout-${variant}`} aria-label={LABEL[variant]}>
      <p className="md-callout-title">
        <VariantIcon variant={variant} />
        <span>{LABEL[variant]}</span>
      </p>
      <div className="md-callout-body">{props.children}</div>
    </aside>
  );
}
