import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

import { initializePairedTokens } from "./environments/paired-token/paired-token-init.ts";
import { initializeDesktopToken, initializeMobileToken } from "./auth/auth-token.ts";
import { AppRoot } from "./app/app-root.tsx";
import { deviceStorage } from "./settings/device-storage.ts";
import { trackHistory } from "./shell/history-position.ts";
import { watchMacFullScreen } from "./shell/mac-full-screen.ts";
import { inMacApp } from "./shell/shell-bridge.ts";
import { registerOfflineWorker } from "./offline/offline-register.ts";
import { hydrateShortcutFile } from "./settings/shortcuts-file-mirror.ts";
import { SHORTCUTS_KEY } from "./shortcuts/shortcut-storage.ts";
import { followVisualViewport } from "./shell/visual-viewport-height.ts";
import { applyPanelMotion } from "./feel/feel-panel-motion.ts";
import { applySavedRoundness } from "./theme/roundness-store.ts";
import { applySavedTypography } from "./typography/typography-store.ts";
import { applySavedTheme } from "./theme/use-theme-choice.ts";
import "@fontsource/ibm-plex-sans/latin-400.css";
import "@fontsource/ibm-plex-sans/latin-500.css";
import "@fontsource/ibm-plex-sans/latin-600.css";
import "@fontsource/ibm-plex-mono/latin-400.css";
import "@fontsource/ibm-plex-mono/latin-500.css";
import "./styles/tokens.css";
import "./styles/motion/panel-motion.css";
import "./styles/base.css";
import "./styles/keycap.css";
import "./styles/checks.css";
import "./styles/typography/typography.css";
import "./styles/buttons.css";
import "./styles/ui-controls.css";
import "./styles/ui-menu.css";
import "./styles/scroll-fade.css";
import "./styles/shell.css";
import "./styles/connection.css";
import "./styles/sidebar.css";
import "./styles/sidebar-row-marks.css";
import "./styles/sidebar-rail.css";
import "./styles/sidebar-drawer.css";
import "./styles/sidebar-sections.css";
import "./styles/sidebar-projects.css";
import "./styles/sidebar/sidebar-section-heads.css";
import "./styles/sidebar-row-actions.css";
import "./styles/forced/forced-colors.css";
import "./styles/state-art.css";
import "./styles/panels.css";
import "./styles/transcript.css";
import "./styles/status-badges.css";
import "./styles/stream-veil.css";
import "./styles/transcript-sync.css";
import "./styles/markdown.css";
import "./styles/markdown-code.css";
import "./styles/markdown-rich.css";
import "./styles/tool.css";
import "./styles/tool-detail.css";
import "./styles/tool-group.css";
import "./styles/turn-fold.css";
import "./styles/approval.css";
import "./styles/question.css";
import "./styles/question-field.css";
import "./styles/composer.css";
import "./styles/harness.css";
import "./styles/search.css";
import "./styles/find.css";
import "./styles/timeline.css";
import "./styles/title.css";
import "./styles/right-pane-layout.css";
import "./styles/session-panel.css";
import "./styles/session-details.css";
import "./styles/publish.css";
import "./styles/ship-bar.css";
import "./styles/merge-split.css";
import "./styles/diff.css";
import "./styles/diff-view/diff-view.css";
import "./styles/diff-view/diff-panel.css";
import "./styles/turn-diff.css";
import "./styles/right-pane-sheet.css";
import "./styles/desktop-panels.css";
import "./styles/desktop-type.css";
import "./styles/desktop-chat.css";
import "./styles/modal.css";
import "./styles/form-fields.css";
import "./styles/theme.css";
import "./styles/palette.css";
import "./styles/palette-rows.css";
import "./styles/folder-browser.css";
import "./styles/workspace-views.css";
import "./styles/touch-targets.css";
import "./styles/chrome-nav.css";
import "./styles/mac-feel.css";
import "./styles/dev.css";

trackHistory();

if (inMacApp()) {
  document.documentElement.dataset.shell = "mac";
  watchMacFullScreen();
}

applySavedTheme();
applySavedRoundness();
applySavedTypography();
applyPanelMotion(document.documentElement);
followVisualViewport();
registerOfflineWorker();

const root = document.getElementById("root");

if (!root) {
  throw new Error("index.html is missing #root");
}

void Promise.all([
  initializeMobileToken(),
  initializeDesktopToken(),
  initializePairedTokens(() => window.localStorage),
  hydrateShortcutFile(deviceStorage(), SHORTCUTS_KEY),
]).then(
  () => {
    createRoot(root).render(
      <StrictMode>
        <AppRoot />
      </StrictMode>,
    );
  },
  (error) => {
    root.textContent = `Markhor could not read secure credentials: ${String(error)}. Reopen the app to retry.`;
    root.setAttribute("role", "alert");
  },
);
