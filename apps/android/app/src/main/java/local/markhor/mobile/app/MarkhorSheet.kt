package local.markhor.mobile.app

import local.markhor.mobile.servers.ChatRef

/* saved as text so rotation keeps it */
sealed interface Sheet {
    data object None : Sheet
    data object Usage : Sheet
    data object Settings : Sheet
    data object AddServer : Sheet
    data class NewChat(val fixture: String = "") : Sheet
    data class Approval(val ref: ChatRef) : Sheet
    data class Question(val ref: ChatRef) : Sheet
    data class Peek(val ref: ChatRef) : Sheet
    data class Stop(val ref: ChatRef) : Sheet
}

fun Sheet.encode(): String = when (this) {
    Sheet.None -> ""
    Sheet.Usage -> "usage"
    Sheet.Settings -> "settings"
    Sheet.AddServer -> "addserver"
    is Sheet.NewChat -> "newchat:$fixture"
    is Sheet.Approval -> "approval:${ref.encode()}"
    is Sheet.Question -> "question:${ref.encode()}"
    is Sheet.Peek -> "peek:${ref.encode()}"
    is Sheet.Stop -> "stop:${ref.encode()}"
}

fun decodeSheet(text: String): Sheet {
    val kind = text.substringBefore(':')
    val rest = text.substringAfter(':', "")
    val ref = ChatRef.decode(rest)

    return when {
        text == "usage" -> Sheet.Usage
        text == "settings" -> Sheet.Settings
        text == "addserver" -> Sheet.AddServer
        kind == "newchat" -> Sheet.NewChat(rest)
        ref == null -> Sheet.None
        kind == "approval" -> Sheet.Approval(ref)
        kind == "question" -> Sheet.Question(ref)
        kind == "peek" -> Sheet.Peek(ref)
        kind == "stop" -> Sheet.Stop(ref)
        else -> Sheet.None
    }
}
