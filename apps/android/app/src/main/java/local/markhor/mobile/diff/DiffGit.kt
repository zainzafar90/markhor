package local.markhor.mobile.diff

import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.app.bind
import local.markhor.mobile.app.call
import local.markhor.mobile.servers.ChatRef

/* true when something was done */
suspend fun MarkhorModel.chatCommitAll(ref: ChatRef, message: String): Result<Boolean> =
    bind(ref.serverId).let { server -> call("commit", server) { it.chatCommitAll(ref.chatId, message, server.ticket) } }

suspend fun MarkhorModel.chatPush(ref: ChatRef): Result<Boolean> =
    bind(ref.serverId).let { server -> call("push", server) { it.chatPush(ref.chatId, server.ticket) } }

fun canCommit(message: String, busy: Boolean): Boolean = !busy && message.isNotBlank()
