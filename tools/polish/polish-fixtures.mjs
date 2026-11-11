/* init scripts run before the app loads; must be self-contained */
/* stands in for the Mac app's injected bridge */
export const FAKE_DESKTOP = {
  fn: () => {
    const done = (value) => () => Promise.resolve(value);
    const shim = { state: { kind: "not_installed" }, link: "/usr/local/bin/markhor", binary: "markhor", path_hint: null };

    window.__markhorShell = {
      desktopPrefs: {
        read: done({ global_shortcut: "CmdOrCtrl+Shift+K", confirm_quit: true, quit_twice: false, spellcheck: true }),
        write: (prefs) => Promise.resolve(prefs),
      },
      updater: { state: done({ kind: "up_to_date" }), check: done({ kind: "up_to_date" }), install: done({ kind: "up_to_date" }), restart: done(undefined) },
      cliShim: { state: done(shim), install: done(shim), remove: done(shim) },
    };
  },
};
