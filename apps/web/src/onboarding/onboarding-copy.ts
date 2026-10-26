export const WELCOME_LINE = "Your coding agents, on your computers, from any screen.";

export const LOOK_LINE = "Pick a look. Change it any time in Settings.";

export const MACHINES_LINE =
  "Zenro runs on each computer you add. Chats run where their folder is.";

export const PROJECT_LINE = "A project is a folder on one of your machines.";

export const NOTIFY_LINE = "Hear when a run finishes, fails or needs you.";

export const DONE_WITH_PROJECT = "Pick a project and start a chat.";

export const DONE_NO_PROJECT = "Add a project to start your first chat.";

export const NO_AGENT_REASON = "No agent is signed in yet; chats can't run until one is";

export const ADD_MACHINE_STEPS: readonly { label: string; command: string }[] = [
  {
    label: "On the new machine, make a private token file for the hub",
    command: "(umask 077 && zenro device add vps-hub --data-dir ~/.zenro > hub.token)",
  },
  {
    label: "Copy it to the hub over SSH",
    command: "scp hub.token <hub-user>@<hub-address>:hub.token",
  },
  {
    label: "On the hub, add the machine",
    command:
      "zenro peer add <name> http://<tailscale-ip>:7420 --token-file hub.token --data-dir ~/.zenro",
  },
  {
    label: "Then delete the token file on both machines",
    command: "rm hub.token",
  },
];
