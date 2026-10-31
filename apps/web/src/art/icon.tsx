import type { ReactElement, ReactNode } from "react";

export function Icon(props: { children: ReactNode; size?: number }): ReactElement {
  const size = props.size ?? 18;

  return (
    <svg
      viewBox="0 0 24 24"
      width={size}
      height={size}
      fill="none"
      stroke="currentColor"
      strokeWidth="1.8"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      {props.children}
    </svg>
  );
}

export function FolderIcon(props: { size?: number }): ReactElement {
  return (
    <Icon size={props.size}>
      <path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" />
    </Icon>
  );
}

export function FolderSearchIcon(props: { size?: number }): ReactElement {
  return (
    <Icon size={props.size}>
      <path d="M12 19H5a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v3" />
      <circle cx="17" cy="16" r="3" />
      <path d="M21 20l-2-2" />
    </Icon>
  );
}

export function ClockIcon(props: { size?: number }): ReactElement {
  return (
    <Icon size={props.size}>
      <circle cx="12" cy="12" r="9" />
      <path d="M12 7v5l3 2" />
    </Icon>
  );
}

export function BranchIcon(props: { size?: number }): ReactElement {
  return (
    <Icon size={props.size}>
      <circle cx="6" cy="5" r="2" />
      <circle cx="6" cy="19" r="2" />
      <circle cx="18" cy="7" r="2" />
      <path d="M6 7v10M18 9c0 5-6 4-11 8" />
    </Icon>
  );
}

export function DotsIcon(props: { size?: number }): ReactElement {
  return (
    <Icon size={props.size}>
      <path d="M5 12h.01M12 12h.01M19 12h.01" strokeWidth="3" />
    </Icon>
  );
}

export function CaretIcon(props: { size?: number }): ReactElement {
  return (
    <Icon size={props.size ?? 12}>
      <path d="M9 6l6 6-6 6" />
    </Icon>
  );
}

export function CheckIcon(props: { size?: number }): ReactElement {
  return (
    <Icon size={props.size}>
      <path d="M5 12.5l4.5 4.5L19 7.5" />
    </Icon>
  );
}

export function CloseIcon(props: { size?: number }): ReactElement {
  return (
    <Icon size={props.size}>
      <path d="M6 6l12 12M18 6L6 18" />
    </Icon>
  );
}

export function BackIcon(props: { size?: number }): ReactElement {
  return (
    <Icon size={props.size}>
      <path d="M15 6l-6 6 6 6" />
    </Icon>
  );
}

export function PanelIcon(props: { size?: number }): ReactElement {
  return (
    <Icon size={props.size}>
      <rect x="3" y="4" width="18" height="16" rx="2" />
      <path d="M15 4v16" />
    </Icon>
  );
}

export function PaperclipIcon(props: { size?: number }): ReactElement {
  return (
    <Icon size={props.size}>
      <path d="m20 11.5-8.2 8.2a5 5 0 0 1-7.1-7.1l8.6-8.6a3.4 3.4 0 0 1 4.8 4.8l-8.4 8.4a1.7 1.7 0 0 1-2.4-2.4l7.7-7.7" />
    </Icon>
  );
}

export function CaptureIcon(props: { size?: number }): ReactElement {
  return (
    <Icon size={props.size}>
      <rect x="3" y="5" width="18" height="14" rx="2" />
      <path d="M3 9h18M9 14h6" />
    </Icon>
  );
}

export function FileIcon(props: { size?: number }): ReactElement {
  return (
    <Icon size={props.size}>
      <path d="M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8z" />
      <path d="M14 3v5h5" />
    </Icon>
  );
}

export function MicIcon(props: { size?: number }): ReactElement {
  return (
    <Icon size={props.size}>
      <rect x="9" y="3" width="6" height="11" rx="3" />
      <path d="M5 11a7 7 0 0 0 14 0M12 18v3" />
    </Icon>
  );
}

export function ArchiveIcon(props: { size?: number }): ReactElement {
  return (
    <Icon size={props.size}>
      <rect x="3" y="4" width="18" height="5" rx="1" />
      <path d="M5 9v9a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V9M10 13h4" />
    </Icon>
  );
}

export function MoveIcon(props: { size?: number }): ReactElement {
  return (
    <Icon size={props.size}>
      <path d="M4 8h13M13 4l4 4-4 4" />
      <path d="M20 16H7M11 12l-4 4 4 4" />
    </Icon>
  );
}

export function ShareIcon(props: { size?: number }): ReactElement {
  return (
    <Icon size={props.size}>
      <path d="M12 15V4M8 8l4-4 4 4" />
      <path d="M5 13v5a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2v-5" />
    </Icon>
  );
}

export function MachineIcon(props: { size?: number }): ReactElement {
  return (
    <Icon size={props.size}>
      <rect x="4" y="5" width="16" height="11" rx="2" />
      <path d="M2.5 19.5h19" />
    </Icon>
  );
}

export function SearchIcon(props: { size?: number }): ReactElement {
  return (
    <Icon size={props.size}>
      <circle cx="11" cy="11" r="7" />
      <path d="M20 20l-3.5-3.5" />
    </Icon>
  );
}
