interface Size {
  readonly width: number;
  readonly height: number;
}

export function coversScreen(
  view: { readonly innerWidth: number; readonly innerHeight: number },
  screen: Size,
): boolean {
  return view.innerWidth >= screen.width && view.innerHeight >= screen.height;
}

/* full screen hides the lights; drop their gap */
export function watchMacFullScreen(): void {
  const root = document.documentElement;
  const sync = () => {
    root.toggleAttribute("data-fullscreen", coversScreen(window, screen));
  };

  sync();
  window.addEventListener("resize", sync);
}
