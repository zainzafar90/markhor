import { copyText } from "../ui/browser-copy.ts";
import { shellPreview } from "./preview-shell.ts";

export async function openFreshTab(
  freshUrl: () => Promise<string | null>,
  say: (note: string | null) => void,
): Promise<void> {
  /* opened in the click or blocked */
  const tab = window.open("about:blank", "_blank");

  if (tab === null) {
    say("The browser blocked the new tab. Allow pop-ups for Markhor and try again.");
    return;
  }

  /* the page gets no opener handle */
  tab.opener = null;

  const url = await freshUrl();

  if (url === null) {
    tab.close();
    say("Could not sign in to a new tab. Reload the preview and try again.");
    return;
  }

  say(null);
  tab.location.replace(url);
}

export async function popOutWindow(
  freshUrl: () => Promise<string | null>,
  say: (note: string | null) => void,
): Promise<void> {
  const shell = shellPreview();

  if (shell === null) {
    say("Pop out is only in the Markhor app.");
    return;
  }

  const url = await freshUrl();

  if (url === null) {
    say("Could not sign in to a new window. Reload the preview and try again.");
    return;
  }

  try {
    await shell.popOut(url);
    say(null);
  } catch (error) {
    console.warn("markhor: pop out refused", error);
    say("The app could not open the preview window.");
  }
}

export async function copyAddress(text: string, say: (note: string | null) => void): Promise<void> {
  const result = await copyText(text);

  say(
    result.kind === "copied"
      ? `Copied ${text}`
      : "The browser blocked copying. Copy the address from the bar instead.",
  );
}
