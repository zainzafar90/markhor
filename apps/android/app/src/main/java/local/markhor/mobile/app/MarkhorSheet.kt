package local.markhor.mobile.app

/* open sheet, saved as text so rotation keeps it */
sealed interface Sheet {
    data object None : Sheet
    data object Usage : Sheet
    data object Settings : Sheet
    data class NewChat(val fixture: String = "") : Sheet
    data class Approval(val chatId: String) : Sheet
    data class Question(val chatId: String) : Sheet
    data class Peek(val chatId: String) : Sheet
    data class Stop(val chatId: String) : Sheet
}

fun Sheet.encode(): String = when (this) {
    Sheet.None -> ""
    Sheet.Usage -> "usage"
    Sheet.Settings -> "settings"
    is Sheet.NewChat -> "newchat:$fixture"
    is Sheet.Approval -> "approval:$chatId"
    is Sheet.Question -> "question:$chatId"
    is Sheet.Peek -> "peek:$chatId"
    is Sheet.Stop -> "stop:$chatId"
}

fun decodeSheet(text: String): Sheet {
    val kind = text.substringBefore(':')
    val id = text.substringAfter(':', "")

    return when {
        text == "usage" -> Sheet.Usage
        text == "settings" -> Sheet.Settings
        kind == "newchat" -> Sheet.NewChat(id)
        id.isEmpty() -> Sheet.None
        kind == "approval" -> Sheet.Approval(id)
        kind == "question" -> Sheet.Question(id)
        kind == "peek" -> Sheet.Peek(id)
        kind == "stop" -> Sheet.Stop(id)
        else -> Sheet.None
    }
}
