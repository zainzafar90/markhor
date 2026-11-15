package local.markhor.mobile.chat

import local.markhor.mobile.core.GalleryItem

/* the one sheet a chat screen can show */
sealed interface ChatSheet {
    data object None : ChatSheet
    data class Stop(val runId: String) : ChatSheet
    data object Settings : ChatSheet
    data class Diff(val chatId: String, val path: String? = null) : ChatSheet
    data object Artifacts : ChatSheet
    data object Tasks : ChatSheet
    data class Files(val chatId: String, val path: String? = null) : ChatSheet
    data class Tool(val key: String) : ChatSheet
    data class Gallery(val item: GalleryItem) : ChatSheet
    data class Copy(val text: String, val speech: String? = null) : ChatSheet
    data class Approval(val chatId: String) : ChatSheet
    data class Question(val chatId: String) : ChatSheet
}
