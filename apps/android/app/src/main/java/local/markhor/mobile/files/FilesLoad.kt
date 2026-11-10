package local.markhor.mobile.files

import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.app.bind
import local.markhor.mobile.app.call
import local.markhor.mobile.core.FileView
import local.markhor.mobile.core.FolderView
import local.markhor.mobile.servers.ChatRef

suspend fun MarkhorModel.chatFolder(ref: ChatRef, folder: String): Result<FolderView> =
    bind(ref.serverId).let { server -> call("chat folder", server) { it.chatFolder(ref.chatId, folder, server.ticket) } }

suspend fun MarkhorModel.chatFile(ref: ChatRef, path: String): Result<FileView> =
    bind(ref.serverId).let { server -> call("chat file", server) { it.chatFile(ref.chatId, path, server.ticket) } }

/* an older load must not overwrite a newer one */
class LoadGeneration {
    private var latest = 0

    fun begin(): Int = ++latest

    fun isLatest(id: Int): Boolean = id == latest
}
