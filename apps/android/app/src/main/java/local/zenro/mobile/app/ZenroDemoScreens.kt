package local.zenro.mobile.app

import kotlinx.coroutines.awaitCancellation
import local.zenro.mobile.core.ApprovalDetail
import local.zenro.mobile.core.AskKind
import local.zenro.mobile.core.CardStatus
import local.zenro.mobile.core.CoreException
import local.zenro.mobile.core.InboxSnapshot
import local.zenro.mobile.core.QuestionDetail

/* demo-only: open a screen straight from an adb extra */
fun sheetForScreen(screen: String?, inbox: InboxSnapshot): Sheet? {
    val asking = inbox.cards.filter { it.ask != null }
    val approvals = asking.filter { it.ask?.kind == AskKind.APPROVAL }.sortedBy { it.title }

    return when (screen) {
        "approval", "approval-scroll", "approval-failed", "approval-loading" -> approvals.firstOrNull()?.let { Sheet.Approval(it.id) }
        "approval-cap" -> approvals.lastOrNull()?.let { Sheet.Approval(it.id) }
        "question", "question-failed" -> asking.firstOrNull { it.ask?.kind == AskKind.QUESTION }?.let { Sheet.Question(it.id) }
        "stop" -> inbox.cards.firstOrNull { it.status == CardStatus.WORKING }?.let { Sheet.Stop(it.id) }
        "usage" -> Sheet.Usage
        "settings" -> Sheet.Settings
        "peek" -> inbox.cards.firstOrNull { it.ask == null }?.let { Sheet.Peek(it.id) }
        else -> null
    }
}

/* a summary that needs scrolling but stays under the cap */
fun demoStretch(launch: Launch, detail: ApprovalDetail): ApprovalDetail {
    if (!launch.demo || launch.screen != "approval-scroll") {
        return detail
    }

    val extra = (1..40).joinToString("\n") { "cp fixtures/seed-$it.json build/seed-$it.json" }
    val summary = "${detail.summary}\n$extra"

    return detail.copy(summary = summary, summaryBytes = summary.length.toUInt())
}

/* demo-only: hold or fail the approval detail so its frame can be shown */
suspend fun demoApprovalGate(launch: Launch): Result<ApprovalDetail>? = when {
    !launch.demo -> null
    launch.screen == "approval-failed" -> Result.failure(CoreException.Offline("demo"))
    launch.screen == "approval-loading" -> awaitCancellation()
    else -> null
}

/* demo-only: fail the question detail so its frame can be shown */
fun demoQuestionGate(launch: Launch): Result<QuestionDetail>? =
    if (launch.demo && launch.screen == "question-failed") Result.failure(CoreException.Offline("demo")) else null
