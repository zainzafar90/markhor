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
        ?: call("approval detail", server) { it.approvalDetail(chatId) }.map { demoStretch(launch, it) }

suspend fun MarkhorModel.decideApproval(server: ServerBinding, approvalId: String, allow: Boolean) =
    call("decide approval", server) { it.decideApproval(approvalId, allow) }

suspend fun MarkhorModel.questionDetail(server: ServerBinding, chatId: String): Result<QuestionDetail> =
    demoQuestionGate(launch) ?: call("question detail", server) { it.questionDetail(chatId) }

suspend fun MarkhorModel.answerQuestion(server: ServerBinding, questionId: String, answers: List<AnswerInput>) =
    call("answer question", server) { it.answerQuestion(questionId, answers) }

suspend fun MarkhorModel.skipQuestion(server: ServerBinding, questionId: String) =
    call("skip question", server) { it.skipQuestion(questionId) }

suspend fun MarkhorModel.shelve(ref: ChatRef) = call("shelve", bind(ref.serverId)) { it.shelve(ref.chatId) }

suspend fun MarkhorModel.unshelve(ref: ChatRef) = call("unshelve", bind(ref.serverId)) { it.unshelve(ref.chatId) }

suspend fun MarkhorModel.stopRun(ref: ChatRef) = call("stop run", bind(ref.serverId)) { it.stopRun(ref.chatId) }

suspend fun MarkhorModel.markSeen(ref: ChatRef) = call("mark seen", bind(ref.serverId)) { it.markSeen(ref.chatId) }

private const val GONE = "That server is no longer paired."

fun MarkhorModel.client(serverId: String): MarkhorClient? = core?.client(serverId)

/* a sheet stays with the pairing that opened it */
fun MarkhorModel.bind(serverId: String): ServerBinding = ServerBinding(serverId, core?.pairingTicket(serverId))

fun MarkhorModel.openChat(ref: ChatRef): Result<ChatHandle> = runCatching {
    client(ref.serverId)?.openChat(ref.chatId) ?: throw CoreException.Invalid(GONE)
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
