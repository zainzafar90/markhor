import type { ReactElement } from "react";

import { MarkhorMark } from "../../art/markhor-mark.tsx";

export function HornMark(props: { draw?: boolean }): ReactElement {
  return <MarkhorMark className="setup-horns" draw={props.draw} size={22} />;
}
