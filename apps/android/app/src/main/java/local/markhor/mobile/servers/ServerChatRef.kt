package local.markhor.mobile.servers

import local.markhor.mobile.core.AwayStop
import local.markhor.mobile.core.InboxCard

/* the same chat id can exist on two servers */
data class ChatRef(val serverId: String, val chatId: String) {
    val key: String get() = "$serverId/$chatId"

    fun encode(): String = key

    companion object {
        fun decode(text: String?): ChatRef? {
            val at = text?.indexOf('/') ?: return null

            if (at <= 0 || at == text.lastIndex) {
                return null
            }

            return ChatRef(text.substring(0, at), text.substring(at + 1))
        }
    }
}

fun InboxCard.ref(): ChatRef = ChatRef(serverId, id)

fun AwayStop.ref(): ChatRef = ChatRef(serverId, id)
