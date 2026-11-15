package local.markhor.mobile.newchat

import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.app.call
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch
import local.markhor.mobile.composer.Staged
import local.markhor.mobile.composer.Upload
import local.markhor.mobile.composer.UploadTarget
import local.markhor.mobile.core.NewChatChoices
import local.markhor.mobile.core.CoreException
import local.markhor.mobile.app.userText
import local.markhor.mobile.servers.ServerBinding

/* the chat is made first, then the file goes up as in any chat */
suspend fun MarkhorModel.uploadForNewChat(
    server: ServerBinding,
    input: StartInput,
    path: String,
    name: String,
    mime: String,
    thumbnail: ByteArray?,
): Result<Pair<String, String>> = call("new chat upload", server) { client ->
    val choices = NewChatChoices(input.model, input.base, server.ticket)
    val chat = client.newChatForFiles(input.projectId, input.agent, input.acpAgent, choices)
    val handle = client.openChat(chat, server.ticket)

    chat to handle.uploadAttachmentFile(path, name, mime, thumbnail, null)
}

suspend fun MarkhorModel.removeNewChatFile(server: ServerBinding, chat: String, id: String): Result<Unit> =
    call("remove new chat file", server) { client -> client.openChat(chat, server.ticket).removeAttachment(id) }

/* archives an unused staged chat */
fun dropStagedChat(model: MarkhorModel, state: NewChatState, scope: CoroutineScope, used: String?) {
    val home = state.files.takeHome() ?: return

    scope.launch { model.call("drop staged chat", home.server) { it.dropStagedChat(home.chat, used, home.server.ticket) } }
}

fun newChatUploadTarget(model: MarkhorModel, state: NewChatState): UploadTarget {
    val files = state.files

    return UploadTarget(
        scope = model.newChatStarter.scope,
        stage = files::stage,
        preview = files::preview,
        finish = { id, result ->
            files.finish(id, result)?.let { state.error = (it as? CoreException)?.let(::userText) ?: "Something went wrong." }
        },
        upload = noAgent,
        bind = { frozenUpload(model, state) },
    )
}

private val noAgent: Upload = { _, _, _, _ -> Result.failure(IllegalStateException("pick an agent first")) }

/* server and choices are read once, at pick time */
private fun frozenUpload(model: MarkhorModel, state: NewChatState): Upload {
    val server = state.server
    val input = state.input() ?: return noAgent

    return { path, name, mime, thumbnail ->
        model.uploadForNewChat(server, input, path, name, mime, thumbnail).mapCatching { (chat, id) -> own(model, state.files, StagedHome(server, chat), id) }
    }
}

/* a result for a closed form is archived, not attached */
private suspend fun own(model: MarkhorModel, files: NewChatFiles, home: StagedHome, id: String): String {
    if (!files.closed) {
        files.home = home

        return id
    }

    model.call("drop late staged chat", home.server) { it.dropStagedChat(home.chat, null, home.server.ticket) }.getOrThrow()

    throw IllegalStateException("form closed")
}

fun removeNewChatFile(model: MarkhorModel, state: NewChatState, scope: CoroutineScope, item: Staged) {
    state.files.remove(item)

    val home = state.files.home ?: return
    val id = item.id ?: return

    scope.launch { model.removeNewChatFile(home.server, home.chat, id).onFailure { state.error = (it as? CoreException)?.let(::userText) ?: "Something went wrong." } }
}
