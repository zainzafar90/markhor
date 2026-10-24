# Problems log

Known problems and gaps, newest first. A later review pass keeps this current: add what it finds, and close entries
with the date, the fix and its evidence. An entry without evidence stays open.

| Opened | Problem | Status |
|---|---|---|
| 2026-10-25 | VPS service wrote the pairing link with its token to journald (stdout). | **closed** 2026-10-25: `StandardOutput=null` in `deploy/linux/zenro.service`; needs a rerun of the installer on the box, and old journal lines rotated or vacuumed. |
| 2026-10-25 | The Mac has no daily backup job like the VPS timer. | open |
| 2026-10-25 | On the Mac, launchd may not stop an agent that detaches from Zenro's process group; systemd's `KillMode=control-group` covers this on the VPS. | open |
| 2026-10-25 | Mac launchd install verified only by dry run and a stubbed `launchctl`; real login start and wake after sleep untested. | open |
| 2026-10-24 | Reconnecting notice has no retry countdown; the client doesn't know the retry time. | open |
| 2026-10-24 | No unread state, so the sidebar has no unread dot. | open |
| 2026-10-24 | Composer footer shows the model only after a run starts in that tab; no environment name. | open |
| 2026-10-24 | No "Worked for" timer after a reload: stored blocks carry no timestamps. | open |
| 2026-10-24 | Half-written Markdown can still shift the stream by up to 26 px once or twice per reply. | open |
| 2026-10-24 | ⌘N is usually taken by Chrome and Safari for a new window. | open |
