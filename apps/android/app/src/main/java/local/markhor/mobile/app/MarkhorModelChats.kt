package local.markhor.mobile.app

import kotlinx.coroutines.CancellationException
import local.markhor.mobile.core.AnswerInput
import local.markhor.mobile.core.ApprovalDetail
import local.markhor.mobile.core.ChatHandle
import local.markhor.mobile.core.CoreException
import local.markhor.mobile.core.MarkhorClient
import local.markhor.mobile.core.MarkhorFleet
import local.markhor.mobile.core.QuestionDetail
import local.markhor.mobile.servers.ChatRef
import local.markhor.mobile.servers.ServerBinding

/* every call goes to the card's own server */
suspend fun MarkhorModel.approvalDetail(server: ServerBinding, chatId: String): Result<ApprovalDetail> =
    demoApprovalGate(launch)
        ?: call("approval detail", server) { it.approvalDetail(chatId, server.ticket) }.map { demoStretch(launch, it) }

suspend fun MarkhorModel.decideApproval(server: ServerBinding, approvalId: String, allow: Boolean) =
    call("decide approval", server) { it.decideApproval(approvalId, allow, server.ticket) }

suspend fun MarkhorModel.questionDetail(server: ServerBinding, chatId: String): Result<QuestionDetail> =
    demoQuestionGate(launch) ?: call("question detail", server) { it.questionDetail(chatId, server.ticket) }

suspend fun MarkhorModel.answerQuestion(server: ServerBinding, questionId: String, answers: List<AnswerInput>) =
    call("answer question", server) { it.answerQuestion(questionId, answers, server.ticket) }

suspend fun MarkhorModel.skipQuestion(server: ServerBinding, questionId: String) =
    call("skip question", server) { it.skipQuestion(questionId, server.ticket) }

suspend fun MarkhorModel.shelve(ref: ChatRef) = bind(ref.serverId).let { server -> call("shelve", server) { it.shelve(ref.chatId, server.ticket) } }

suspend fun MarkhorModel.unshelve(ref: ChatRef) = bind(ref.serverId).let { server -> call("unshelve", server) { it.unshelve(ref.chatId, server.ticket) } }

suspend fun MarkhorModel.stopRun(ref: ChatRef) = bind(ref.serverId).let { server -> call("stop run", server) { it.stopRun(ref.chatId, server.ticket) } }

suspend fun MarkhorModel.markSeen(ref: ChatRef) = bind(ref.serverId).let { server -> call("mark seen", server) { it.markSeen(ref.chatId, server.ticket) } }

private const val GONE = "That server is no longer paired."

fun MarkhorModel.client(serverId: String): MarkhorClient? = core?.client(serverId)

/* sheet stays with the pairing that opened it */
fun MarkhorModel.bind(serverId: String): ServerBinding = ServerBinding(serverId, core?.pairingTicket(serverId))

fun MarkhorModel.openChat(ref: ChatRef): Result<ChatHandle> = runCatching {
    client(ref.serverId)?.openChat(ref.chatId, core?.pairingTicket(ref.serverId)) ?: throw CoreException.Invalid(GONE)
}.onFailure { (it as? CoreException)?.let { e -> logFailure("open chat", e) } }

internal suspend fun <T> MarkhorModel.call(step: String, binding: ServerBinding, work: suspend (MarkhorClient) -> T): Result<T> {
    val held = binding.ticket?.let { core?.clientForTicket(binding.serverId, it) }
        ?: return Result.failure(CoreException.Invalid(GONE))

    return guarded(step) { work(held) }
}

internal suspend fun <T> MarkhorModel.fleetCall(step: String, work: suspend (MarkhorFleet) -> T): Result<T> {
    val held = core ?: return Result.failure(IllegalStateException("not started"))

    return guarded(step) { work(held) }
}

private suspend fun <T> guarded(step: String, work: suspend () -> T): Result<T> = try {
    Result.success(work())
} catch (cancelled: CancellationException) {
    throw cancelled
} catch (error: CoreException) {
    logFailure(step, error)
    Result.failure(error)
}
