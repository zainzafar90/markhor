NEEDS FIX

Reviewed `origin/main...origin/fix/web-p1-batch-2` at `fed3a478501845069cb2091ec5767061d789065f`.

**Previously open P1s**

1. **STILL OPEN — microphone ownership.** The reported error and timeout scenarios now wait for `end`, but an `abort()` exception is treated as closure even though cancellation returns `false`. A simulated active recognizer reproduced voice mode acquiring the claim before an `end` event. Keep the claim until closure is confirmed. Whether a real browser throws in this state remains unverified. [dictation-browser.ts:150](https://github.com/zainzafar90/zenro/blob/fed3a478501845069cb2091ec5767061d789065f/apps/web/src/dictation/dictation-browser.ts#L150)

2. **STILL OPEN — multi-send draft cleanup.** The original “run tests on production” and indentation cases pass. But if the user clears the draft and retypes the same text while the send is pending, equality with the submitted text causes the new draft to be cleared. Track whether an edit occurred, rather than comparing text alone. [composer-submit-consume.ts:27](https://github.com/zainzafar90/zenro/blob/fed3a478501845069cb2091ec5767061d789065f/apps/web/src/composer/composer-submit-consume.ts#L27)

3. **CLOSED — PR-review filename instructions.** The full source label now appears inside the quoted reference, and the instruction-like filename stays on that quoted line. [reply-comment-format.ts:95](https://github.com/zainzafar90/zenro/blob/fed3a478501845069cb2091ec5767061d789065f/apps/web/src/reply-comments/reply-comment-format.ts#L95)

4. **STILL OPEN — rich-chunk recovery.** Reload is a reasonable recovery path, but the notice promises drafts are kept when they are not always durable. I reproduced a waiting attachment disappearing after reload; only finished uploads are persisted. Text can also be lost when browser storage writes fail. Preserve or explicitly protect unsaved state before reload. [rich-chunk-notice.tsx:14](https://github.com/zainzafar90/zenro/blob/fed3a478501845069cb2091ec5767061d789065f/apps/web/src/markdown/rich-chunk-notice.tsx#L14), [attachment-staging.ts:48](https://github.com/zainzafar90/zenro/blob/fed3a478501845069cb2091ec5767061d789065f/apps/web/src/attachments/attachment-staging.ts#L48)

**Prior P2s**

- **CLOSED — HTTP diagram nonce:** it now uses `getRandomValues`; the focused test passes with an API that has no `randomUUID`. [rich-diagram-nonce.ts:2](https://github.com/zainzafar90/zenro/blob/fed3a478501845069cb2091ec5767061d789065f/apps/web/src/markdown/rich-diagram-nonce.ts#L2)
- **CLOSED — unrelated highlights discarded after a stall:** queued requests with other patterns are resubmitted to a replacement worker. [project-search-highlight-client.ts:86](https://github.com/zainzafar90/zenro/blob/fed3a478501845069cb2091ec5767061d789065f/apps/web/src/project-search/project-search-highlight-client.ts#L86)
- **CLOSED — typing extends the stalled worker’s deadline:** new requests no longer rearm its existing timer. [project-search-highlight-client.ts:81](https://github.com/zainzafar90/zenro/blob/fed3a478501845069cb2091ec5767061d789065f/apps/web/src/project-search/project-search-highlight-client.ts#L81)
- **CLOSED — filename sanitization changes the path:** JSON escaping distinguishes the newline filename from the `?` filename and round-trips it. [reply-comment-format.ts:79](https://github.com/zainzafar90/zenro/blob/fed3a478501845069cb2091ec5767061d789065f/apps/web/src/reply-comments/reply-comment-format.ts#L79)

The four P1s already closed in round 1 remain closed on this branch: [consent recheck](https://github.com/zainzafar90/zenro/blob/fed3a478501845069cb2091ec5767061d789065f/apps/web/src/voice/voice-mode-controller.ts#L106), [speech constructor check](https://github.com/zainzafar90/zenro/blob/fed3a478501845069cb2091ec5767061d789065f/apps/web/src/voice/voice-synth-browser-api.ts#L65), [diagram CSP](https://github.com/zainzafar90/zenro/blob/fed3a478501845069cb2091ec5767061d789065f/apps/web/src/markdown/rich-diagram-frame.ts#L88), and [regex worker isolation](https://github.com/zainzafar90/zenro/blob/fed3a478501845069cb2091ec5767061d789065f/apps/web/src/project-search/project-search-highlight-spawn.ts#L11).

**New bugs**

- **P3 — older comment messages lose their structured display.** A previously valid sent block starting `1. src/a.ts:12` now fails parsing. In a mixed block, reply jump links disappear too. A branch-to-main probe reproduced the regression. Accept the old format when reading history without emitting it for new sends. [reply-comment-parse.ts:30](https://github.com/zainzafar90/zenro/blob/fed3a478501845069cb2091ec5767061d789065f/apps/web/src/reply-comments/reply-comment-parse.ts#L30)
- **P3 — an ordinary quote can be mistaken for a file label.** Quoting `file "src/a.ts":12` parses it as source metadata, leaving an empty quote and no jump back to the reply. Use an unambiguous encoding for source labels. [reply-comment-parse.ts:47](https://github.com/zainzafar90/zenro/blob/fed3a478501845069cb2091ec5767061d789065f/apps/web/src/reply-comments/reply-comment-parse.ts#L47)

**Removable code**

Both earlier notes are **CLOSED**: [`take` requires IDs](https://github.com/zainzafar90/zenro/blob/fed3a478501845069cb2091ec5767061d789065f/apps/web/src/attachments/attachment-staging.ts#L173), and [`realBrowserSpeech` no longer accepts a test-only scope](https://github.com/zainzafar90/zenro/blob/fed3a478501845069cb2091ec5767061d789065f/apps/web/src/voice/voice-synth-browser-api.ts#L65). One new candidate is the optional `source` argument to [`frameNonce`](https://github.com/zainzafar90/zenro/blob/fed3a478501845069cb2091ec5767061d789065f/apps/web/src/markdown/rich-diagram-nonce.ts#L2): only tests supply it and can set the crypto global instead.

**Confidence: 97% in NEEDS FIX.** The branch passed 65 focused unit tests loaded from the pinned Git revision; independent probes reproduced the draft and parsing cases. The checkout stayed unchanged.

🟡 Not checked: full build/typecheck, Chromium or WebKit reload, and a real microphone. No browser was opened.

