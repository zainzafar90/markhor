package local.markhor.mobile.servers

import local.markhor.mobile.core.ConnectionState

enum class StatusTone { Good, Warn, Bad, Quiet }

fun statusWord(state: ConnectionState): String = when (state) {
    ConnectionState.CONNECTED -> "Connected"
    ConnectionState.CONNECTING -> "Connecting"
    ConnectionState.RECONNECTING -> "Reconnecting"
    ConnectionState.OFFLINE -> "Offline"
    ConnectionState.SUSPENDED -> "Paused"
    ConnectionState.UNPAIRED -> "Not paired"
}

fun statusTone(state: ConnectionState): StatusTone = when (state) {
    ConnectionState.CONNECTED -> StatusTone.Good
    ConnectionState.CONNECTING, ConnectionState.RECONNECTING -> StatusTone.Warn
    ConnectionState.OFFLINE -> StatusTone.Bad
    ConnectionState.SUSPENDED, ConnectionState.UNPAIRED -> StatusTone.Quiet
}
