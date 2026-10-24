import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

import { AppRoot } from "./app/app-root.tsx";
import "./styles/tokens.css";
import "./styles/base.css";
import "./styles/shell.css";
import "./styles/sidebar.css";
import "./styles/sidebar-rail.css";
import "./styles/sidebar-sections.css";
import "./styles/sidebar-projects.css";
import "./styles/sidebar-row-actions.css";
import "./styles/state-art.css";
import "./styles/panels.css";
import "./styles/transcript.css";
import "./styles/transcript-sync.css";
import "./styles/markdown.css";
import "./styles/markdown-code.css";
import "./styles/tool.css";
import "./styles/approval.css";
import "./styles/question.css";
import "./styles/question-field.css";
import "./styles/composer.css";
import "./styles/harness.css";
import "./styles/search.css";
import "./styles/title.css";
import "./styles/session-panel.css";
import "./styles/publish.css";
import "./styles/diff.css";
import "./styles/right-pane-sheet.css";
import "./styles/modal.css";
import "./styles/folder-browser.css";
import "./styles/workspace-views.css";
import "./styles/dev.css";

const root = document.getElementById("root");

if (!root) {
  throw new Error("index.html is missing #root");
}

createRoot(root).render(
  <StrictMode>
    <AppRoot />
  </StrictMode>,
);
