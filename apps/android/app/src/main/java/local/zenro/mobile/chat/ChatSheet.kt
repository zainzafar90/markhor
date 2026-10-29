package local.zenro.mobile.chat

/* the one sheet a chat screen can show */
sealed interface ChatSheet {
    data object None : ChatSheet
    data class Stop(val runId: String) : ChatSheet
    data object Model : ChatSheet
    data object Effort : ChatSheet
    data object Permission : ChatSheet
    data object Plan : ChatSheet
    data class Tool(val key: String) : ChatSheet
    data class Copy(val text: String) : ChatSheet
    data class Approval(val chatId: String) : ChatSheet
    data class Question(val chatId: String) : ChatSheet
}
