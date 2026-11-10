package local.markhor.mobile.diff

import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.app.bind
import local.markhor.mobile.app.call
import local.markhor.mobile.core.BranchChoices
import local.markhor.mobile.core.GitOutcome
import local.markhor.mobile.servers.ChatRef

sealed interface BranchStep {
    val branch: String

    data class Switch(override val branch: String) : BranchStep
    data class Create(override val branch: String) : BranchStep
}

fun branchNotice(outcome: GitOutcome, step: BranchStep): String = when (outcome) {
    is GitOutcome.NeedsConfirm -> outcome.question
    GitOutcome.Nothing -> "Already on ${step.branch}."
    GitOutcome.Done -> if (step is BranchStep.Create) "Created ${step.branch}." else "Switched to ${step.branch}."
}

fun branchQuery(text: String): String? = text.trim().ifEmpty { null }

fun shownBranch(fetched: String?, view: String?): String? = fetched ?: view

fun canCreateBranch(name: String, busy: Boolean): Boolean = !busy && name.isNotBlank()

suspend fun MarkhorModel.loadBranches(ref: ChatRef, search: String?): Result<BranchChoices> =
    bind(ref.serverId).let { server ->
        call("list branches", server) { it.chatBranches(ref.chatId, search, server.ticket) }
    }

suspend fun MarkhorModel.sendBranch(ref: ChatRef, step: BranchStep): Result<GitOutcome> =
    bind(ref.serverId).let { server ->
        call("change branch", server) {
            when (step) {
                is BranchStep.Switch -> it.chatSwitchBranch(ref.chatId, step.branch, server.ticket)
                is BranchStep.Create -> it.chatCreateBranch(ref.chatId, step.branch, server.ticket)
            }
        }
    }
