import type { ReactElement } from "react";

import type { SettingsSectionId } from "./settings-sections.ts";

const PATHS: Record<SettingsSectionId, ReactElement> = {
  general: (
    <>
      <circle cx="8" cy="8" r="2.2" />
      <path d="M8 1.5v2M8 12.5v2M1.5 8h2M12.5 8h2M3.4 3.4l1.4 1.4M11.2 11.2l1.4 1.4M3.4 12.6l1.4-1.4M11.2 4.8l1.4-1.4" />
    </>
  ),
  appearance: (
    <>
      <circle cx="8" cy="8" r="6" />
      <path d="M8 2a6 6 0 0 1 0 12z" fill="currentColor" />
    </>
  ),
  notifications: (
    <>
      <path d="M4 11V7a4 4 0 0 1 8 0v4l1.2 1.5H2.8z" />
      <path d="M6.5 14h3" />
    </>
  ),
  voice: (
    <>
      <rect x="6" y="1.5" width="4" height="8" rx="2" />
      <path d="M3.5 7.5a4.5 4.5 0 0 0 9 0M8 12v2.5" />
    </>
  ),
  browser: (
    <>
      <circle cx="8" cy="8" r="6" />
      <path d="M2 8h12M8 2c2 2 2 10 0 12M8 2c-2 2-2 10 0 12" />
    </>
  ),
  desktop: (
    <>
      <rect x="2" y="3" width="12" height="8" rx="1.5" />
      <path d="M5.5 13.5h5" />
    </>
  ),
  shortcuts: (
    <>
      <rect x="1.5" y="4" width="13" height="8" rx="2" />
      <path d="M4.5 7h1M7.5 7h1M10.5 7h1M5 9.5h6" />
    </>
  ),
  worktrees: (
    <>
      <circle cx="4" cy="3.5" r="1.5" />
      <circle cx="4" cy="12.5" r="1.5" />
      <circle cx="12" cy="6" r="1.5" />
      <path d="M4 5v6M12 7.5c0 2.5-4 2-8 3.5" />
    </>
  ),
  servers: (
    <>
      <rect x="2" y="2.5" width="12" height="4.5" rx="1.5" />
      <rect x="2" y="9" width="12" height="4.5" rx="1.5" />
      <path d="M4.5 4.8h.1M4.5 11.3h.1" />
    </>
  ),
  schedules: (
    <>
      <circle cx="8" cy="8" r="6" />
      <path d="M8 4.5V8l2.5 1.5" />
    </>
  ),
  agents: (
    <>
      <rect x="2.5" y="4.5" width="11" height="8" rx="2.5" />
      <path d="M8 2v2.5M6 8.2v1M10 8.2v1" />
    </>
  ),
  about: (
    <>
      <circle cx="8" cy="8" r="6" />
      <path d="M8 7.2v4M8 4.8h.1" />
    </>
  ),
};

export function SectionIcon(props: { id: SettingsSectionId }): ReactElement {
  return (
    <svg
      className="settings-nav-icon"
      viewBox="0 0 16 16"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.4"
      aria-hidden="true"
    >
      {PATHS[props.id]}
    </svg>
  );
}
