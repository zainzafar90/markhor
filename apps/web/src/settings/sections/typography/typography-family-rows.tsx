import { useSyncExternalStore, type ReactElement } from "react";

import {
  saveFontFamily,
  typographyStore,
  type FamilyKind,
} from "../../../typography/typography-store.ts";
import { FontFamilyRow } from "./font-family-row.tsx";

type FamilyRowSpec = {
  kind: FamilyKind;
  title: string;
  note: string;
  placeholder: string;
  fallback: string;
};

const ROWS: readonly FamilyRowSpec[] = [
  {
    kind: "ui",
    title: "Interface font",
    note: "An installed font for the app. Comma-separate a few to add fallbacks.",
    placeholder: "Inter, Helvetica Neue",
    fallback: "IBM Plex Sans",
  },
  {
    kind: "code",
    title: "Code font",
    note: "An installed monospace font for code blocks and diffs.",
    placeholder: "JetBrains Mono",
    fallback: "IBM Plex Mono",
  },
  {
    kind: "composer",
    title: "Prompt font",
    note: "An installed font for the message box. Empty follows the interface font.",
    placeholder: "Inter",
    fallback: "Interface font",
  },
];

export function TypographyFamilyRows(): ReactElement {
  const { families } = useSyncExternalStore(typographyStore.subscribe, typographyStore.get);

  return (
    <>
      {ROWS.map((row) => (
        <FontFamilyRow
          key={row.kind}
          title={row.title}
          note={row.note}
          placeholder={row.placeholder}
          fallback={row.fallback}
          saved={families[row.kind]}
          save={(input) => saveFontFamily(row.kind, input)}
        />
      ))}
    </>
  );
}
