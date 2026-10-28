const FONT_WAIT_MS = 1_500;

export async function waitForTerminalFont(
  fonts: Pick<FontFaceSet, "load">,
  font: string,
): Promise<void> {
  let timer: ReturnType<typeof setTimeout> | undefined;

  try {
    await Promise.race([
      fonts.load(font),
      new Promise<void>((resolve) => {
        timer = setTimeout(resolve, FONT_WAIT_MS);
      }),
    ]);
  } catch {
    /* unavailable fonts must not block the terminal */
  } finally {
    clearTimeout(timer);
  }
}
