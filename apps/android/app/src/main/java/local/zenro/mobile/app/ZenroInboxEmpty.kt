package local.zenro.mobile.app

import local.zenro.mobile.core.ConnectionState
import local.zenro.mobile.core.InboxSnapshot

fun emptyInbox() = InboxSnapshot(
    revision = 0uL,
    connection = ConnectionState.CONNECTING,
    updating = false,
    serverNewer = false,
    cards = emptyList(),
    shelf = emptyList(),
    away = null,
)
