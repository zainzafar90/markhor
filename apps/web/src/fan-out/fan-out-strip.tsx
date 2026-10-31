import type { ReactElement } from "react";

import { lazyPane } from "../ui/lazy-pane.tsx";
import { useFanOutContext } from "./fan-out-context.tsx";
import { FanOutStatus } from "./fan-out-status.tsx";

const FanOutEditor = lazyPane(
  () => import("./fan-out-editor.tsx"),
  (module) => module.FanOutEditor,
);

export function FanOutStrip(): ReactElement | null {
  const fanOut = useFanOutContext();

  if (fanOut === null) {
    return null;
  }

  return (
    <>
      {fanOut.on && <FanOutEditor fanOut={fanOut} />}
      <FanOutStatus send={fanOut.send} />
    </>
  );
}
