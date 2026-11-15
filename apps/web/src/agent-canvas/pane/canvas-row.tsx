import type { ReactElement } from "react";

import { rowLabel } from "../canvas-text.ts";
import type { CanvasItem } from "../layout/canvas-items.ts";
import { PAD, type Row } from "../layout/canvas-layout.ts";
import { CanvasImageTile } from "../tile/canvas-image-tile.tsx";
import { tileMode, type LiveState } from "../tile/canvas-live-state.ts";
import { CanvasPageTile, type PageTileActions } from "../tile/canvas-page-tile.tsx";

export type RowActions = PageTileActions & { onImage(path: string): void };

export function CanvasRow(props: {
  row: Row;
  width: number;
  conversationId: string;
  live: LiveState;
  rendered: ReadonlySet<string>;
  actions: RowActions;
}): ReactElement {
  const { row, live, rendered, actions } = props;

  return (
    <section
      className="canvas-row"
      aria-label={rowLabel(row.turn, row.label)}
      style={{ top: row.y, width: props.width }}
    >
      <h3 className="canvas-row-label" title={row.label} style={{ left: PAD }}>
        {row.label}
      </h3>
      {row.tiles.map(({ item, frame }) => (
        <TileSlot key={item.path} item={item} left={frame.x} top={frame.y - row.y} width={frame.w}>
          {item.kind === "page" ? (
            <CanvasPageTile
              conversationId={props.conversationId}
              item={item}
              mode={tileMode(live, item.path, rendered)}
              actions={actions}
            />
          ) : (
            <CanvasImageTile item={item} near={rendered.has(item.path)} onOpen={actions.onImage} />
          )}
        </TileSlot>
      ))}
    </section>
  );
}

function TileSlot(props: {
  item: CanvasItem;
  left: number;
  top: number;
  width: number;
  children: ReactElement;
}): ReactElement {
  const { left, top, width } = props;

  return (
    <div className="canvas-tile" data-tile={props.item.path} style={{ left, top, width }}>
      {props.children}
    </div>
  );
}
