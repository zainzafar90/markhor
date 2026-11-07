import type { ReactElement } from "react";

import { Icon } from "./icon.tsx";

export function ServerIcon(props: { size?: number }): ReactElement {
  return (
    <Icon size={props.size}>
      <rect x="3" y="4" width="18" height="6.5" rx="2" />
      <rect x="3" y="13.5" width="18" height="6.5" rx="2" />
      <path d="M7 7.25h.01M7 16.75h.01" />
    </Icon>
  );
}

export function DiffIcon(props: { size?: number }): ReactElement {
  return (
    <Icon size={props.size}>
      <rect x="3.5" y="3.5" width="17" height="17" rx="3" />
      <path d="M8 9.5h8M12 7v5M8 16h8" />
    </Icon>
  );
}
