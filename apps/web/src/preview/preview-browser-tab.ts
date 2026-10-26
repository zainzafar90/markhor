import { shellPreview } from "./preview-shell.ts";

/* a new tab for the preview, signed in with a ticket made after the click */
export async function openFreshTab(
  freshUrl: () => Promise<string | null>,
  say: (note: string | null) => void,
): Promise<void> {
  /* opened now, in the click, so the browser allows it */
  const tab = window.open("about:blank", "_blank");

  if (tab === null) {
    say("The browser blocked the new tab. Allow pop-ups for Zenro and try again.");
    return;
  }

  /* the previewed page must not hold a handle back to Zenro */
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

/* the desktop app's own window, which has no bridge and no downloads */
export async function popOutWindow(
  freshUrl: () => Promise<string | null>,
  say: (note: string | null) => void,
): Promise<void> {
  const shell = shellPreview();

  if (shell === null) {
    say("Pop out is only in the Zenro app.");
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
    console.warn("zenro: pop out refused", error);
    say("The app could not open the preview window.");
  }
}

export async function copyText(text: string, say: (note: string | null) => void): Promise<void> {
  try {
    await navigator.clipboard.writeText(text);
    say(`Copied ${text}`);
  } catch (error) {
    console.warn("zenro: clipboard write refused", error);
    say("The browser blocked copying. Copy the address from the bar instead.");
  }
}
