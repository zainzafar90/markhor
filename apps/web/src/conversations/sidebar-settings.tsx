import type { ReactElement } from "react";

import type { Harness } from "../contract/harness-contract.ts";
import { HARNESS_LABEL, type HarnessPicker as Picker } from "../harness/harness-choice.ts";
import { HarnessPicker } from "../harness/harness-picker.tsx";

function AgentLine(props: { picker: Picker }): ReactElement | null {
  const { picker } = props;

  if (picker.kind === "single") {
    return <p className="sidebar-note">New chats use {HARNESS_LABEL[picker.harness]}.</p>;
  }

  if (picker.kind === "unknown") {
    return <p className="sidebar-note">Checking which agents are on…</p>;
  }

  return null;
}

export function SidebarSettings(props: {
  picker: Picker;
  onChoose(harness: Harness): void;
}): ReactElement {
  return (
    <section className="sidebar-settings">
      <h2 className="sidebar-section-title">Settings</h2>
      <HarnessPicker picker={props.picker} onChoose={props.onChoose} />
      <AgentLine picker={props.picker} />
      <p className="sidebar-note">The theme follows your system.</p>
    </section>
  );
}
