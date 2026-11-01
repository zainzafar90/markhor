package local.markhor.mobile.app

import local.markhor.mobile.core.AnswerInput
import local.markhor.mobile.core.ApprovalDetail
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
