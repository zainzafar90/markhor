package local.markhor.mobile.diff

import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.app.bind
import local.markhor.mobile.app.call
import local.markhor.mobile.core.GitAnswer
import local.markhor.mobile.core.GitOutcome
import local.markhor.mobile.servers.ChatRef

sealed interface GitStep {
    val name: String

    data class Commit(val message: String) : GitStep { override val name = "commit" }
    data object Push : GitStep { override val name = "push" }
}

sealed interface GitResult {
    data class Notice(val text: String) : GitResult
    data class Ask(val question: String) : GitResult
}

fun gitResult(outcome: GitOutcome, step: GitStep): GitResult = when (outcome) {
    is GitOutcome.NeedsConfirm -> GitResult.Ask(outcome.question)
    GitOutcome.Done -> GitResult.Notice(if (step is GitStep.Commit) "Committed." else "Pushed.")
    GitOutcome.Nothing -> GitResult.Notice(if (step is GitStep.Commit) "Nothing to commit." else "Nothing to push.")
}

suspend fun MarkhorModel.sendGit(ref: ChatRef, step: GitStep, answer: GitAnswer): Result<GitOutcome> =
    bind(ref.serverId).let { server ->
        call(step.name, server) {
            when (step) {
                is GitStep.Commit -> it.chatCommitAll(ref.chatId, step.message, answer, server.ticket)
                GitStep.Push -> it.chatPush(ref.chatId, answer, server.ticket)
            }
        }
    }

fun canCommit(message: String, busy: Boolean): Boolean = !busy && message.isNotBlank()
