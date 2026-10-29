package local.zenro.mobile.chat

import local.zenro.mobile.core.CardStatus
import local.zenro.mobile.core.ChatHeader
import local.zenro.mobile.core.ChatStatus

/* the one place header status becomes a ring status */
fun ringStatus(header: ChatHeader): CardStatus = when (header.status) {
    ChatStatus.IDLE -> CardStatus.DONE
    ChatStatus.QUEUED -> CardStatus.QUEUED
    ChatStatus.WORKING -> CardStatus.WORKING
    ChatStatus.NEEDS_YOU -> CardStatus.NEEDS_YOU
    ChatStatus.PAUSED -> CardStatus.QUEUED
}
