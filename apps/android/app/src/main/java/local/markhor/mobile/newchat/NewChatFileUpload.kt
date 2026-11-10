package local.markhor.mobile.newchat

import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.app.call
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch
import local.markhor.mobile.composer.Staged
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

    chat to handle.uploadAttachmentFile(path, name, mime, thumbnail)
}

suspend fun MarkhorModel.removeNewChatFile(server: ServerBinding, chat: String, id: String): Result<Unit> =
    call("remove new chat file", server) { client -> client.openChat(chat, server.ticket).removeAttachment(id) }

/* archives an unused staged chat */
fun dropStagedChat(model: MarkhorModel, state: NewChatState, scope: CoroutineScope, used: String?) {
    val chat = state.files.takeHome() ?: return
    val server = state.server

    scope.launch { model.call("drop staged chat", server) { it.dropStagedChat(chat, used, server.ticket) } }
}

fun newChatUploadTarget(model: MarkhorModel, state: NewChatState): UploadTarget {
    val files = state.files

    return UploadTarget(
        scope = model.newChatStarter.scope,
        stage = files::stage,
        finish = { id, result ->
            files.finish(id, result)?.let { state.error = (it as? CoreException)?.let(::userText) ?: "Something went wrong." }
        },
        upload = { path, name, mime, thumbnail ->
            when (val input = state.input()) {
                null -> Result.failure(IllegalStateException("pick an agent first"))
                else -> model.uploadForNewChat(state.server, input, path, name, mime, thumbnail).onSuccess { files.home = it.first }.map { it.second }
            }
        },
    )
}

fun removeNewChatFile(model: MarkhorModel, state: NewChatState, scope: CoroutineScope, item: Staged) {
    state.files.remove(item)

    val chat = state.files.home ?: return
    val id = item.id ?: return

    scope.launch { model.removeNewChatFile(state.server, chat, id).onFailure { state.error = (it as? CoreException)?.let(::userText) ?: "Something went wrong." } }
}
