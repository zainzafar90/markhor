package local.markhor.mobile.deck

import local.markhor.mobile.core.AgentKind
import local.markhor.mobile.core.CardStatus
import local.markhor.mobile.core.InboxCard

fun card(id: String, status: CardStatus, unread: Boolean = false, waiting: Long? = null) = InboxCard(
    id = id,
    serverId = "",
    serverName = null,
    title = id,
    projectId = null,
    projectName = null,
    agent = AgentKind.CLAUDE,
    status = status,
    stepsDone = 0u,
    stepsTotal = 0u,
    activeAtMs = 0L,
    waitingSinceMs = waiting,
    ask = null,
    failReason = null,
    unsentNote = null,
    changes = null,
    unread = unread,
    pinned = false,
    backgroundTasks = 0u,
)
