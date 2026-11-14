import type { ReactElement } from "react";

import "./update-notice.css";

export function BuildNotice(): ReactElement {
  return (
    <section className="update-notice" aria-label="Markhor update">
      <p className="update-notice-title" role="status">
        Markhor was updated
      </p>
      <div className="update-notice-actions">
        <button
          type="button"
          className="button small primary"
          onClick={() => window.location.reload()}
        >
          Reload
        </button>
      </div>
    </section>
  );
}
