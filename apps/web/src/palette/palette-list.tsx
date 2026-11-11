import { useEffect, type ReactElement } from "react";

import { CaretIcon, CheckIcon } from "../art/icon.tsx";
import { HighlightedText } from "../search/highlighted-text.ts";
import { ThemeSwatch } from "../theme/theme-list.tsx";
import { serializeThemeChoice, type ThemeChoice } from "../theme/theme-choice.ts";
import { useThemeState } from "../theme/use-theme-choice.ts";
import { PaletteActionIcon } from "./palette-action-icon.tsx";
import { PaletteModeIcon } from "./palette-mode-icon.tsx";
import type { PaletteItem, PaletteSection } from "./palette-item.ts";

type PaletteListProps = {
  listId: string;
  sections: readonly PaletteSection[];
  active: number;
  query: string;
  optionId(index: number): string;
  onActive(index: number): void;
  onPick(item: PaletteItem): void;
};

function CurrentMark(props: { choice: ThemeChoice }): ReactElement | null {
  const { choice } = useThemeState();

  const current = serializeThemeChoice(choice) === serializeThemeChoice(props.choice);

  /* fixed slot: detail column never shifts */
  return (
    <span className="palette-more palette-check" aria-label={current ? "Current theme" : undefined}>
      {current && <CheckIcon size={14} />}
    </span>
  );
}

function Row(props: {
  item: PaletteItem;
  id: string;
  selected: boolean;
  query: string;
  onActive(): void;
  onPick(): void;
}): ReactElement {
  const { item } = props;
  const opens = item.target.kind === "submenu";

  return (
    <div
      id={props.id}
      role="option"
      aria-selected={props.selected}
      aria-disabled={item.disabled || undefined}
      aria-haspopup={opens ? "listbox" : undefined}
      className={item.target.kind === "hit" ? "palette-row palette-hit" : "palette-row"}
      onMouseDown={(event) => event.preventDefault()}
      onMouseMove={props.onActive}
      onClick={props.onPick}
    >
      {item.target.kind === "theme" &&
        (item.target.swatch ? (
          <ThemeSwatch theme={item.target.swatch} />
        ) : (
          <PaletteModeIcon choice={item.target.choice} />
        ))}
      {item.target.kind === "action" && <PaletteActionIcon id={item.target.action} />}
      {item.target.kind === "submenu" && <PaletteActionIcon id={item.target.menu} />}
      <span className="palette-label">
        <HighlightedText text={item.label} query={props.query} />
      </span>
      {item.detail !== "" && <span className="palette-detail">{item.detail}</span>}
      {item.target.kind === "theme" && <CurrentMark choice={item.target.choice} />}
      {opens && (
        <span className="palette-more" aria-hidden="true">
          <CaretIcon size={11} />
        </span>
      )}
    </div>
  );
}

/* options are indexed flat across sections */
export function PaletteList(props: PaletteListProps): ReactElement {
  const activeId = props.active >= 0 ? props.optionId(props.active) : null;
  const starts = props.sections.map((_, at) =>
    props.sections.slice(0, at).reduce((sum, each) => sum + each.items.length, 0),
  );

  useEffect(() => {
    if (activeId) {
      document.getElementById(activeId)?.scrollIntoView({ block: "nearest" });
    }
  }, [activeId]);

  return (
    <div className="palette-list" role="listbox" id={props.listId} aria-label="Results">
      {props.sections.map((section, sectionAt) => {
        const titleId = `${props.listId}-${section.id}`;

        return (
          <div key={section.id} role="group" aria-labelledby={titleId}>
            <div className="palette-section" id={titleId} role="presentation">
              {section.title}
            </div>
            {section.items.map((item, itemAt) => {
              const at = (starts[sectionAt] ?? 0) + itemAt;

              return (
                <Row
                  key={item.key}
                  item={item}
                  id={props.optionId(at)}
                  selected={at === props.active}
                  query={props.query}
                  onActive={() => props.onActive(at)}
                  onPick={() => props.onPick(item)}
                />
              );
            })}
          </div>
        );
      })}
    </div>
  );
}
