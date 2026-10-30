export const WELCOME_LINE = "Run Claude Code, Codex, OpenCode and Pi together, in one place.";

export const WELCOME_ACCENT = "AI";

export const LOOK_LINE = "Pick a look. Change it any time in Settings.";

export const MACHINES_LINE =
  "Markhor runs on each computer you add. Chats run where their folder is.";

export const PROJECT_LINE = "A project is a folder on one of your machines.";

export const NOTIFY_LINE = "Hear when a run finishes, fails or needs you.";

export const NOTIFY_LINE_NATIVE = "Hear when a chat needs you.";

export const DONE_WITH_PROJECT = "Pick a project and start a chat.";

export const DONE_NO_PROJECT = "Add a project to start your first chat.";

export const NO_AGENT_REASON = "No agent is signed in yet; chats can't run until one is";

export const ADD_MACHINE_STEPS: readonly { label: string; command: string }[] = [
  {
    label:
      "On the new machine, add it to the hub over SSH. The token goes through the pipe, not a file you handle",
    command:
      "~/.local/bin/markhor device add vps-hub --hub --data-dir ~/.markhor | ssh <user>@<hub-address> '~/.local/bin/markhor peer add <name> http://<this-machine-tailscale-ip>:7420 --data-dir ~/.markhor'",
  },
];
