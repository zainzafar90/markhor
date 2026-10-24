export function TranscriptSidebar({
  fixture,
  intakeSelected,
  open,
  onSelect,
  onSelectIntake,
}: {
  /** Selected history fixture, or null while another view is shown. */
  fixture: string | null;
  intakeSelected: boolean;
  open: boolean;
  onSelect: (fixture: string) => void;
  onSelectIntake: () => void;
}) {
  return (
    <aside className={open ? "sidebar open" : "sidebar"}>
      <a className="wordmark" href="/">
        ✳ <span>zenro</span>
        <small>LOCAL</small>
      </a>
      <div className="environment">
        <span className="status-dot" /> Offline workspace <span>⌄</span>
      </div>
      <div className="rail-heading">
        TRANSCRIPTS <span>＋</span>
      </div>
      {["F1", "F2", "F3"].map((name) => (
        <button
          className={`session ${fixture === name ? "selected" : ""}`}
          key={name}
          aria-pressed={fixture === name}
          onClick={() => onSelect(name)}
        >
          <span className="session-icon">{name === "F3" ? "⌘" : "◌"}</span>
          <span>
            <strong>
              {name === "F1"
                ? "A smaller beginning"
                : name === "F2"
                  ? "Keeping the whole story"
                  : "Beyond the viewport"}
            </strong>
            <small>
              {name} · {name === "F1" ? "1,000 messages" : "50,000+ messages"}
            </small>
          </span>
        </button>
      ))}
      <div className="rail-heading">QUEUE</div>
      <button
        className={`session ${intakeSelected ? "selected" : ""}`}
        aria-pressed={intakeSelected}
        onClick={onSelectIntake}
      >
        <span className="session-icon">⇢</span>
        <span>
          <strong>Queue intake</strong>
          <small>Local server · stored, not run</small>
        </span>
      </button>
      <div className="rail-note">
        <span>◇</span>
        <p>
          Native sessions.
          <br />A calmer workspace.
        </p>
      </div>
      <footer className="rail-footer">
        <span className="avatar">Z</span>
        <span>
          Zain's workspace<small>Read-only fixture</small>
        </span>
      </footer>
    </aside>
  );
}
