export const WELCOME_TITLE = "Your AI coding workspace.";

export const WELCOME_LINE = "Your agents, on your machines, in one place.";

export const NOTIFY_LINE_NATIVE = "Hear when a chat needs you.";

export const INSTALL_LINE = "Not installed. Run its install command in a terminal on this machine.";

export const OFF_PATH_LINE = "Installed, but this server can't find it on its PATH.";

export const NO_AGENT_REASON = "No agent is signed in yet; chats can't run until one is";

export const ADD_MACHINE_STEPS: readonly { label: string; command: string }[] = [
  {
    label:
      "On the new machine, add it to the hub over SSH. The token goes through the pipe, not a file you handle",
    command:
      "~/.local/bin/markhor device add vps-hub --hub --data-dir ~/.markhor | ssh <user>@<hub-address> '~/.local/bin/markhor peer add <name> http://<this-machine-tailscale-ip>:7420 --data-dir ~/.markhor'",
  },
];
