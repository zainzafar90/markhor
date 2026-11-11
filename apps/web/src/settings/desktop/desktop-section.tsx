import type { ReactElement } from "react";

import { SettingsGroup, SettingsProblem, SettingsRow } from "../page/settings-row.tsx";
import { SettingsSwitch } from "../page/settings-switch.tsx";
import { AcceleratorField, Keycaps } from "./accelerator-field.tsx";
import { CliShimRow } from "./cli-shim-row.tsx";
import { UpdatesRow } from "./updates-row.tsx";
import { useDesktopPrefs } from "./use-desktop-prefs.ts";

export function DesktopSection(): ReactElement {
  const { prefs, problem, change } = useDesktopPrefs();

  if (prefs === null) {
    return (
      <SettingsGroup title="This Mac">
        <SettingsRow title="Desktop app" note={problem ?? "Reading the desktop settings…"} />
      </SettingsGroup>
    );
  }

  return (
    <SettingsGroup title="This Mac" note="Saved on this Mac, not on your server.">
      <SettingsRow
        title="Focus shortcut"
        note={
          <>
            Works from any app. Use a modifier, such as <Keycaps token="CmdOrCtrl+Shift+K" />. Leave
            empty for none.
          </>
        }
      >
        <AcceleratorField
          label="Focus shortcut"
          value={prefs.global_shortcut ?? ""}
          onCommit={(global_shortcut) =>
            change({ global_shortcut: global_shortcut.trim() === "" ? null : global_shortcut })
          }
        />
      </SettingsRow>
      <SettingsRow
        title="Confirm before quitting"
        note="Asks first when chats are running or waiting on you. The server keeps running either way."
      >
        <SettingsSwitch
          label="Confirm before quitting"
          checked={prefs.confirm_quit}
          onChange={(confirm_quit) => change({ confirm_quit })}
        />
      </SettingsRow>
      <SettingsRow
        title="Press quit twice"
        note="The first press shows a hint. A second press within a moment quits."
      >
        <SettingsSwitch
          label="Press quit twice"
          checked={prefs.quit_twice}
          onChange={(quit_twice) => change({ quit_twice })}
        />
      </SettingsRow>
      <SettingsRow
        title="Check spelling while typing"
        note="Underlines misspelt words in text boxes."
      >
        <SettingsSwitch
          label="Check spelling while typing"
          checked={prefs.spellcheck}
          onChange={(spellcheck) => change({ spellcheck })}
        />
      </SettingsRow>
      <CliShimRow />
      <UpdatesRow />
      {problem !== null && <SettingsProblem>{problem}</SettingsProblem>}
    </SettingsGroup>
  );
}
