export const WELCOME_LINE = "Run your coding agents side by side, on any machine.";

export const NOTIFY_LINE_NATIVE = "Hear when a chat needs you.";

export const INSTALL_LINE = "Not installed. Run its install command in a terminal on this machine.";

export const OFF_PATH_LINE = "Installed, but this server can't find it on its PATH.";

export const NO_AGENT_REASON = "No agent is signed in yet; chats can't run until one is";

const MARKHOR = "~/.local/bin/markhor";

export const ADD_MACHINE_MINT: readonly string[] = [
  MARKHOR,
  "device",
  "add",
  "vps-hub",
  "--hub",
  "--data-dir",
  "~/.markhor",
];

export const ADD_MACHINE_ADD: readonly string[] = [
  MARKHOR,
  "peer",
  "add",
  "<name>",
  "http://<this-machine-tailscale-ip>:7420",
  "--data-dir",
  "~/.markhor",
];

export const ADD_MACHINE_STEPS: readonly { label: string; command: string }[] = [
  {
    label:
      "On the new machine, add it to the hub over SSH. The token goes through the pipe, not a file you handle",
    command: `${ADD_MACHINE_MINT.join(" ")} | ssh <user>@<hub-address> '${ADD_MACHINE_ADD.join(" ")}'`,
  },
];
