package local.zenro.mobile.deck

import local.zenro.mobile.core.AgentKind
import local.zenro.mobile.core.CardStatus
import local.zenro.mobile.core.InboxCard

fun card(id: String, status: CardStatus, unread: Boolean = false, waiting: Long? = null) = InboxCard(
    id = id,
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
    changes = null,
    unread = unread,
    pinned = false,
)
