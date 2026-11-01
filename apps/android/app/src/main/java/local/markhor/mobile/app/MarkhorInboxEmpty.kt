package local.markhor.mobile.app

import local.markhor.mobile.core.ConnectionState
import local.markhor.mobile.core.InboxSnapshot

fun emptyInbox() = InboxSnapshot(
    revision = 0uL,
    connection = ConnectionState.CONNECTING,
    updating = false,
    serverNewer = false,
    cards = emptyList(),
    shelf = emptyList(),
    away = null,
    offlineServers = emptyList(),
)
