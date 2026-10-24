import { TranscriptSidebar } from "./transcript-sidebar";
import { useState } from "react";
import { IntakeView } from "../intake/intake-view";
import { beginSwitch } from "../transcript/baseline-metrics";
import { TranscriptView } from "../transcript/transcript-view";

export type WorkspaceView = "history" | "intake";

function initialView(): WorkspaceView {
  return window.location.hash === "#intake" ? "intake" : "history";
}

export function WorkspaceShell() {
  const [fixture, setFixture] = useState("F2");
  const [view, setView] = useState<WorkspaceView>(initialView);
  const [navigationOpen, setNavigationOpen] = useState(false);
  const [theme, setTheme] = useState("dark");

  function showView(next: WorkspaceView) {
    setView(next);
    setNavigationOpen(false);
    const { pathname, search } = window.location;
    window.history.replaceState(null, "", next === "intake" ? "#intake" : pathname + search);
  }

  const themeToggle = (
    <button
      aria-label="Toggle color theme"
      onClick={() => setTheme(theme === "dark" ? "light" : "dark")}
    >
      {theme === "dark" ? "☼" : "☾"}
    </button>
  );

  return (
    <div className="workspace" data-theme={theme}>
      <TranscriptSidebar
        fixture={view === "history" ? fixture : null}
        intakeSelected={view === "intake"}
        open={navigationOpen}
        onSelect={(name) => {
          beginSwitch();
          setFixture(name);
          showView("history");
        }}
        onSelectIntake={() => showView("intake")}
      />
      {view === "intake" ? (
        <IntakeView
          onToggleNavigation={() => setNavigationOpen(!navigationOpen)}
          headerActions={themeToggle}
        />
      ) : (
        <main className="conversation">
          <header className="conversation-header">
            <button
              className="mobile-nav"
              aria-label="Toggle conversations"
              onClick={() => setNavigationOpen(!navigationOpen)}
            >
              ☰
            </button>
            <div>
              <h1>
                {fixture === "F3"
                  ? "Beyond the viewport"
                  : fixture === "F1"
                    ? "A smaller beginning"
                    : "Keeping the whole story"}
              </h1>
              <p>
                Transcript study <span>·</span> No provider connected
              </p>
            </div>
            <div className="header-actions">
              <span className="fixture-badge">Read-only</span>
              {themeToggle}
            </div>
          </header>
          <TranscriptView key={fixture} fixture={fixture} />
          <div className="composer-area">
            <div className="composer">
              <textarea aria-label="Draft preview" placeholder="A little room to think…" disabled />
              <div>
                <span>Local transcript preview</span>
                <button disabled aria-label="Send unavailable in read-only preview">
                  ↑
                </button>
              </div>
            </div>
            <p className="composer-hint">History stays readable. Execution comes later.</p>
          </div>
        </main>
      )}
    </div>
  );
}
