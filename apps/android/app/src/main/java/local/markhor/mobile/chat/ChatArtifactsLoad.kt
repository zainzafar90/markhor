package local.markhor.mobile.chat

import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.app.bind
import local.markhor.mobile.app.call
import local.markhor.mobile.core.ArtifactEntry
import local.markhor.mobile.core.ChangedFile
import local.markhor.mobile.core.galleryProjectItem
import local.markhor.mobile.servers.ChatRef

suspend fun MarkhorModel.chatChangedFiles(ref: ChatRef): Result<List<ChangedFile>> =
    bind(ref.serverId).let { server -> call("changed files", server) { it.chatChangedFiles(ref.chatId, server.ticket) } }

/* a page opens as a file here: this app cannot play it */
fun openArtifact(entry: ArtifactEntry, chatId: String): ChatSheet = when {
    entry.page -> ChatSheet.Files(chatId, entry.path)
    entry.kind == local.markhor.mobile.core.FileCardKind.IMAGE -> ChatSheet.Gallery(galleryProjectItem(entry.path, entry.name))
    else -> ChatSheet.Files(chatId, entry.path)
}

fun artifactActions(
    model: MarkhorModel,
    serverId: String,
    chatId: String?,
    chat: ChatModel,
    actions: ChatActions,
    show: (ChatSheet) -> Unit,
    jump: (String) -> Unit,
): ArtifactActions = ArtifactActions(
    thumbnail = actions::projectThumbnail,
    open = { entry -> chatId?.let { show(openArtifact(entry, it)) } },
    jump = jump,
    openChanged = { entry -> chatId?.let { show(ChatSheet.Diff(it, entry.path)) } },
    reload = { chatId?.let { chat.artifacts.reload { model.chatChangedFiles(ChatRef(serverId, it)) } } },
)
