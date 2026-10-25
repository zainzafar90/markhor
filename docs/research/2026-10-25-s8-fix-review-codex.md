**NO-GO on declaring the scrolling issue fixed.** Reviewing `b461a30` found one scroll regression and three weaknesses in S8. The DOM style ownership is correct, but the app’s pin is not always the final scroll write.

## Findings, most severe first

### 1. P1 — A deferred library correction can undo the bottom pin and disable following

**Location:** [use-transcript-scroll.ts:53](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/use-transcript-scroll.ts:53), [use-transcript-scroll.ts:65](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/use-transcript-scroll.ts:65).

**Failure scenario:** While following, a width change or other reflow increases an overscan row above the viewport and the last visible row in the same ResizeObserver batch. The virtualizer:

1. Tries to compensate for the upper row’s growth before the canvas grows; the browser clamps that write.
2. Updates canvas height and row positions.
3. Calls the app, which pins to the new bottom.
4. Retries its earlier clamped correction **after the app callback**, overwriting the pin.

That retry is explicit in [virtual-core/index.ts:671](/Users/zainzafar/projects/fun/zenro/apps/web/node_modules/.pnpm/@tanstack+virtual-core@3.19.7/node_modules/@tanstack/virtual-core/src/index.ts:671) and [index.ts:1298](/Users/zainzafar/projects/fun/zenro/apps/web/node_modules/.pnpm/@tanstack+virtual-core@3.19.7/node_modules/@tanstack/virtual-core/src/index.ts:1298).

When the visible range remains unchanged, direct mode skips the React commit that previously retried the correction before the app’s follow layout effect.

**Evidence:** Using the installed adapter/core and the actual app callback in a mocked DOM/hook harness:

- Initial `scrollTop`: **692**
- Upper row grows **100 px**; last row grows **50 px**
- App pins to **842**
- Library retries **792**
- Final gap: **50 px**
- React renders: **0**
- The next `keepsFollowing()` reading returns **false**, because the library’s write looks like scrolling upward.

Modeling the parent’s React sizing/layout-effect order leaves a zero gap.

**Fix:** Use `instance.scrollToEnd()` for the callback’s pin. Its command path clears the pending correction before writing. The same harness with that substitution retained following and produced a **0 px** gap. Add a regression covering simultaneous upper-row and last-row resizing with an unchanged range.

### 2. P2 — The late ResizeObserver does not necessarily observe the layout that paints

**Location:** [scenario-follow.ts:73](/Users/zainzafar/projects/fun/zenro/tools/bench/src/scenario-follow.ts:73).

**Failure scenario:** Creating the probe after the app’s observers puts it last in an observer broadcast, not last in the complete rendering update. An earlier observer can change or mount deeper rows, causing another layout and observer broadcast before paint. The shallow tick has not resized again, so the probe does not run again.

A bad state introduced in that later pass can paint and then be repaired in the next rAF, before the probe’s next reading. Conversely, the probe can count a transient state that a later pass repairs before paint. The [HTML rendering algorithm](https://html.spec.whatwg.org/multipage/webappapis.html#update-the-rendering) explicitly repeats layout and ResizeObserver delivery before updating the rendered interface.

**Evidence:** Running the actual `samplePinned()` function in a scheduling model following that ordering produced:

- Probe: **0 off-bottom readings out of 3**
- Final layout of the first modeled frame: **64 px off bottom**
- Following frame: repaired before the next probe reading

This demonstrates the sampling blind spot; it is not browser paint evidence.

**Fix:** Treat this observer as a pre-paint geometry diagnostic. Validate the painted-frame gate using controlled browser frame capture/stepping, with an adversarial second-observer-pass case. Merely changing observer creation order cannot establish the claimed guarantee.

### 3. P2 — The new overlap gate passes when its target is missing

**Location:** [scenario-follow.ts:65](/Users/zainzafar/projects/fun/zenro/tools/bench/src/scenario-follow.ts:65), [bench-gates-follow.ts:19](/Users/zainzafar/projects/fun/zenro/tools/bench/src/bench-gates-follow.ts:19).

**Failure scenario:** If the newest row or Working line fails to render, the overlap check silently skips that reading. Nevertheless, `paintedFrames` increases and `tailOverlapFrames` remains zero.

A correctly sized but blank canvas can therefore pass both geometry gates. `.transcript-tail` also accepts the settled end marker, rather than requiring the Working line.

**Fix:** During active-stream sampling, require the expected newest block and `.run-working` to be mounted and visible. Count missing or incorrect targets as failures, and report valid target readings separately from tick callbacks.

### 4. P2 — The “stays put” gate can pass after a substantial reading-position jump

**Location:** [scenario-follow.ts:116](/Users/zainzafar/projects/fun/zenro/tools/bench/src/scenario-follow.ts:116), [bench-gates-follow.ts:26](/Users/zainzafar/projects/fun/zenro/tools/bench/src/bench-gates-follow.ts:26). **Pre-existing weakness retained by this merge.**

**Failure scenario:** The gate checks only the final distance from the bottom. Streaming growth can make that distance large despite an unwanted scroll.

For example, with a 600 px viewport:

- Start at bottom: height **1600**, top **1000**
- User scrolls upward: top **700**
- Content grows to **2250**
- An unwanted write moves top to **1200**

The reader has jumped **500 px**, but the final gap is **450 px**, so the gate passes.

**Fix:** Record a visible row’s key and viewport-relative position after the wheel action, then check its stability throughout subsequent frames. Retain the final gap as an additional assertion.

## Remaining interaction and ownership review

I read installed **react-virtual 3.14.22**, **virtual-core 3.19.7**, and the compiled adapter. Direct mode suppresses size-only renders too when range and scrolling state stay unchanged.

| Area | Source assessment |
|---|---|
| Competing styles | No remaining transcript writer fights the library. JSX relinquishes canvas height and row transform. `.transcript-row` retains the required absolute positioning with `top: 0; left: 0`. The sidebar’s virtualizer is separate. |
| Row keys and reordering | Stable block IDs remain both virtualizer keys and React keys. Store order changes independently trigger rendering. |
| Changing row heights | Row ResizeObserver measurement remains active. `BlockRow` updates through its own store subscription. Finding 1 affects the resulting scroll correction. |
| Loading older messages | Key-and-offset anchoring remains intact in source. The adapter grows the canvas before `_willUpdate`; no separate prepend regression identified. |
| Chat switching | `ConversationView` is keyed by conversation ID, so switching remounts transcript state and DOM caches. |
| Approval jump | The chip retains its own scroll subscription and uses the core’s `scrollToIndex()` command. No separate direct-mode regression identified. |
| Search and focus | Store subscriptions still trigger focus rendering and the centering layout effect. Highlighting remains React-owned. |
| Phone width | Width-driven row measurements remain supported, but simultaneous reflow exposes finding 1. |
| Reduced motion | Row positioning has no transform transition. Existing reduced-motion rules still disable animation, transitions, and smooth scrolling. |

These are source assessments, not completed browser interaction tests.

## S2/S3/S7 evidence

The committed report records these before → after values:

| Scenario | Before → after |
|---|---|
| S2 FPS | 60.0 → 60.0; no long tasks in either run |
| S3 event-to-paint p95 | A: 42.1 → 40.7 ms; B: 36.1 → 36.4 ms |
| S7 warm-switch p95 | 8.4 → 8.9 ms |
| S7 preloaded-switch p95 | 22.6 → 23.7 ms |

All remain within their gates. S7 is slightly slower in this single comparison; this does not establish a repeatable regression. The [report identifies its revision as `fe0b7de+dirty`](/Users/zainzafar/projects/fun/zenro/docs/perf/2026-10-25-full.md:3), and I did not independently rerun those benchmarks.

Verification completed: **25 focused transcript tests passed**, both package typechecks passed, and changed-file lint/format checks passed. The callback and scheduling reproductions ran in memory. I made no file changes.

**Confidence: 90% in these findings.** Production build, full benchmarks, and desktop/phone browser flows remain unverified.

Browser verification was blocked because the browser tool requires approval and this session’s approval policy is `never`.

🟢 Review complete: one scroll regression and three S8 probe weaknesses identified.
