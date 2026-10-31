package local.markhor.mobile.ask

import local.markhor.mobile.core.AllowBlock
import local.markhor.mobile.core.ConnectionState

/* Allow needs all of these */
fun allowEnabled(
    canAllow: Boolean,
    blocked: AllowBlock?,
    reachedEnd: Boolean,
    connection: ConnectionState,
): Boolean = canAllow && blocked == null && reachedEnd && connection == ConnectionState.CONNECTED

/* shown instead of Allow when unverifiable */
fun blockedNotice(blocked: AllowBlock?): String? = when (blocked) {
    AllowBlock.TOO_LONG -> "Too long to check on the phone; open it on the Mac"
    AllowBlock.NOT_LIVE -> "Not connected live. Reconnect to allow."
    null -> null
}
