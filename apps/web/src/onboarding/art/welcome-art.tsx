import type { ReactElement } from "react";

import art from "./goat-hero.webp";

/* width and height reserve the box so nothing jumps */
export function WelcomeArt(): ReactElement {
  return (
    <div className="welcome-art" aria-hidden="true">
      <img src={art} alt="" width={1536} height={1024} decoding="async" fetchPriority="high" />
    </div>
  );
}
