package local.zenro.mobile.ask

import local.zenro.mobile.core.AllowBlock
import local.zenro.mobile.core.ConnectionState

/* Allow needs all of these; any gap leaves only Deny */
fun allowEnabled(
    canAllow: Boolean,
    blocked: AllowBlock?,
    reachedEnd: Boolean,
    connection: ConnectionState,
): Boolean = canAllow && blocked == null && reachedEnd && connection == ConnectionState.CONNECTED

/* shown in place of Allow when the phone cannot vouch for the command */
fun blockedNotice(blocked: AllowBlock?): String? = when (blocked) {
    AllowBlock.TOO_LONG -> "Too long to check on the phone; open it on the Mac"
    AllowBlock.NOT_LIVE -> "Not connected live. Reconnect to allow."
    null -> null
}
