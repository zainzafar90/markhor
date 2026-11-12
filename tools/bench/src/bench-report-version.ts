/* bump when a measurement changes meaning */
export const PROBE_VERSION = 4;

export const VERSION_LINE =
  `Probe/method version ${PROBE_VERSION}: paint stamps are frame-credited and WebKit footprint ` +
  "gates read the system WKWebView. Do not compare against version 1 reports without the notes below.";

export const VERSION_METHOD = [
  "- **Method version 2, paint stopwatch:** version 1 stamped a DOM change at the *next* " +
    "`requestAnimationFrame` plus a `MessageChannel` turn. When the app changed the DOM inside a " +
    "`requestAnimationFrame` callback, that change painted in the same frame but the stamp waited for the next one, " +
    "adding up to one frame (about 16 ms at 60 Hz). Version 2 runs one persistent ticker (`requestAnimationFrame`, " +
    "then a `MessageChannel` turn that fires after that frame's paint) and credits every change to the first " +
    "paint turn after it. It ends at the main thread's post-paint, like version 1; it does not include compositor " +
    "or GPU time. Affected rows: every `Event → paint`, find, strip, composer, steer, file, dictation, " +
    "onboarding and shortcut paint timings that use the page probe.",
  "- **Method version 2, WebKit footprint:** Playwright's WebKit grows its WebContent footprint by about " +
    "1.3 MiB/s with a bare page that only reads the event stream, and an idle app page grows at the same " +
    "rate; the same bare page in the system WKWebView stays flat. So the S3 A/B footprint and S4 growth gates " +
    "now run in the system WKWebView (macOS only, the same targets). Elsewhere they are reported as not " +
    "measurable. The Playwright WebKit footprint stays in the notes as harness-inflated, not a gate.",
  "- **Method version 3, S4 growth:** WebKit's compositor buffers (the `graphics` row of `footprint`) swing by " +
    "about 200 MiB with repaint and not with cycles, so the S4 growth gate subtracts that row from both readings. " +
    "The totals are still printed. The S3 A/B gates stay on total footprint.",
  "- **Method version 4, frame-aligned key paint:** version 3 added the key's work to the whole paint frame, " +
    "counting the work twice when that frame began before the key's render finished. Version 4 counts the " +
    "frame only from the later of its start and the render's end. Affects the S11 composer rows.",
];
