import { useLayoutEffect, useRef, useState, type ReactElement } from "react";

import { PAGE_REFERRER, STILL_SANDBOX } from "../../agent-pages/page-sandbox.ts";
import { stillScale } from "./show-page-scale.ts";

/* scripts off; never interactive */
export function PageStill(props: { src: string }): ReactElement {
  const box = useRef<HTMLDivElement>(null);
  const [scale, setScale] = useState<number | null>(null);

  useLayoutEffect(() => {
    const element = box.current;

    if (element === null) {
      return undefined;
    }

    const measure = (): void => setScale(stillScale(element.clientWidth));
    const resized = new ResizeObserver(measure);

    measure();
    resized.observe(element);

    return () => resized.disconnect();
  }, []);

  return (
    <div ref={box} className="page-still-box" aria-hidden="true">
      {scale !== null && (
        <iframe
          className="page-still"
          src={props.src}
          title=""
          sandbox={STILL_SANDBOX}
          loading="lazy"
          tabIndex={-1}
          aria-hidden="true"
          referrerPolicy={PAGE_REFERRER}
          style={{ transform: `scale(${scale})` }}
        />
      )}
    </div>
  );
}
