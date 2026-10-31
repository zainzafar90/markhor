import type { ReactElement, ReactNode } from "react";

import "./settings-item.css";

export function SettingsItem(props: {
  main: ReactNode;
  actions?: ReactNode;
  below?: ReactNode;
  off?: boolean;
}): ReactElement {
  return (
    <li className="settings-item" data-off={props.off ? "true" : undefined}>
      <div className="settings-item-line">
        <div className="settings-item-main">{props.main}</div>
        {props.actions && (
          <div className="settings-item-actions settings-hover">{props.actions}</div>
        )}
      </div>
      {props.below}
    </li>
  );
}

export function SettingsList(props: { children: ReactNode }): ReactElement {
  return <ul className="settings-list">{props.children}</ul>;
}
