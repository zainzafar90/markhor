import type { ReactElement } from "react";

import { lazyPane } from "../../ui/lazy-pane.tsx";
import type { SettingsScope } from "./settings-scope.ts";
import type { SettingsSectionId } from "./settings-sections.ts";

const General = lazyPane(
  () => import("../sections/general-section.tsx"),
  (module) => module.GeneralSection,
);
const Appearance = lazyPane(
  () => import("../sections/appearance-section.tsx"),
  (module) => module.AppearanceSection,
);
const Notifications = lazyPane(
  () => import("../sections/notifications-section.tsx"),
  (module) => module.NotificationsSection,
);
const Browser = lazyPane(
  () => import("../sections/browser/browser-section.tsx"),
  (module) => module.BrowserSection,
);
const Voice = lazyPane(
  () => import("../sections/voice-section.tsx"),
  (module) => module.VoiceSection,
);
const Shortcuts = lazyPane(
  () => import("../sections/shortcuts-section.tsx"),
  (module) => module.ShortcutsSection,
);
const Desktop = lazyPane(
  () => import("../desktop/desktop-section.tsx"),
  (module) => module.DesktopSection,
);
const Worktrees = lazyPane(
  () => import("../sections/worktrees-section.tsx"),
  (module) => module.WorktreesSection,
);
const Servers = lazyPane(
  () => import("../sections/servers-section.tsx"),
  (module) => module.ServersSection,
);
const Agents = lazyPane(
  () => import("../sections/agents-section.tsx"),
  (module) => module.AgentsSection,
);
const Schedules = lazyPane(
  () => import("../sections/schedules/schedules-section.tsx"),
  (module) => module.SchedulesSection,
);
const About = lazyPane(
  () => import("../sections/about-section.tsx"),
  (module) => module.AboutSection,
);

export function SettingsSectionBody(props: {
  id: SettingsSectionId;
  scope: SettingsScope;
}): ReactElement {
  switch (props.id) {
    case "general":
      return <General />;
    case "appearance":
      return <Appearance />;
    case "notifications":
      return <Notifications />;
    case "browser":
      return <Browser />;
    case "voice":
      return <Voice />;
    case "shortcuts":
      return <Shortcuts scope={props.scope} />;
    case "desktop":
      return <Desktop />;
    case "worktrees":
      return <Worktrees scope={props.scope} />;
    case "servers":
      return <Servers scope={props.scope} />;
    case "agents":
      return <Agents scope={props.scope} />;
    case "schedules":
      return <Schedules scope={props.scope} />;
    case "about":
      return <About />;
  }
}
