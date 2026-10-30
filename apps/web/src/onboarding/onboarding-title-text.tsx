import type { ReactElement } from "react";

/* the one accent word is teal; the rest stays plain */
export function TitleText(props: { title: string; accent?: string }): ReactElement {
  const { title, accent } = props;
  const at = accent === undefined ? -1 : title.indexOf(accent);

  if (accent === undefined || at < 0) {
    return <>{title}</>;
  }

  return (
    <>
      {title.slice(0, at)}
      <span className="onboarding-accent">{accent}</span>
      {title.slice(at + accent.length)}
    </>
  );
}
