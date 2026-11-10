import type { ReactElement } from "react";

import { TypographyDisplayRows } from "./typography-display-rows.tsx";
import { TypographyFamilyRows } from "./typography-family-rows.tsx";
import { TypographySizeRows } from "./typography-size-rows.tsx";

export function TypographyRows(): ReactElement {
  return (
    <>
      <TypographyFamilyRows />
      <TypographySizeRows />
      <TypographyDisplayRows />
    </>
  );
}
