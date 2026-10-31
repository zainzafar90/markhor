import type { EnvironmentRef } from "../app/app-session.ts";
import { MachineIcon } from "../art/icon.tsx";
import type { SelectChoice } from "../ui/select-choices.ts";

export function machineSelectChoices(
  sessions: readonly { environment: EnvironmentRef }[],
  statuses: ReadonlyMap<string, string>,
): SelectChoice<string>[] {
  return sessions.map(({ environment }) => {
    const online = statuses.get(environment.key) === "online";

    return {
      value: environment.key,
      label: environment.label,
      icon: <MachineIcon size={15} />,
      ...(online ? {} : { hint: "Offline", disabled: true }),
    };
  });
}
