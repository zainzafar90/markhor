package local.markhor.mobile.diff

import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.app.bind
import local.markhor.mobile.app.call
import local.markhor.mobile.core.DiffView
import local.markhor.mobile.servers.ChatRef

suspend fun MarkhorModel.chatDiff(ref: ChatRef): Result<DiffView> =
    bind(ref.serverId).let { server -> call("chat diff", server) { it.chatDiff(ref.chatId, server.ticket) } }
