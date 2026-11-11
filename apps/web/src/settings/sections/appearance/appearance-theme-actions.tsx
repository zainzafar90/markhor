import type { ReactElement } from "react";

import { IconButton } from "../../../ui/icon-button.tsx";
import type { usePublishedTheme } from "../../../theme/published/use-published-theme.ts";
import type { Theme } from "../../../theme/theme-roles.ts";
import type { ThemeDialog } from "./appearance-theme-rows.tsx";

function Glyph(props: { d: string }): ReactElement {
  return (
    <svg
      viewBox="0 0 16 16"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.5"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <path d={props.d} />
    </svg>
  );
}

const IMPORT = "M8 2.5v8M4.8 7.5 8 10.7l3.2-3.2M3 13.5h10";
const ONLINE = "M11 7a4 4 0 1 1-8 0 4 4 0 0 1 8 0zM10 10l3.5 3.5";
const DESIGN =
  "M8 2a6 6 0 1 0 0 12c1.2 0 1.5-.9 1-1.7-.6-1 .1-2.3 1.4-2.3H12a2 2 0 0 0 2-2c0-3.3-2.7-6-6-6zM5 8h.1M6.5 5h.1M10 5h.1";
const SHARE = "M8 10V2.5M5 5l3-2.8L11 5M3.5 8.5V13h9V8.5";
const STOP = "M4 4l8 8M12 4l-8 8";

export function ThemeActions(props: {
  published: Theme | null;
  sharing: ReturnType<typeof usePublishedTheme>;
  onDialog(dialog: ThemeDialog): void;
}): ReactElement {
  const { sharing } = props;

  return (
    <>
      <IconButton label="Import a theme" onClick={() => props.onDialog("import")}>
        <Glyph d={IMPORT} />
      </IconButton>
      <IconButton label="Find a theme on Open VSX" onClick={() => props.onDialog("online")}>
        <Glyph d={ONLINE} />
      </IconButton>
      <IconButton label="Design a theme" onClick={() => props.onDialog("design")}>
        <Glyph d={DESIGN} />
      </IconButton>
      <IconButton
        label={
          sharing.local === null
            ? "Share a theme (choose a custom theme first)"
            : "Share this theme"
        }
        disabled={sharing.saving || sharing.local === null}
        onClick={() => sharing.local && sharing.share(sharing.local)}
      >
        <Glyph d={SHARE} />
      </IconButton>
      {props.published && (
        <IconButton label="Stop sharing" disabled={sharing.saving} onClick={sharing.stop}>
          <Glyph d={STOP} />
        </IconButton>
      )}
    </>
  );
}
