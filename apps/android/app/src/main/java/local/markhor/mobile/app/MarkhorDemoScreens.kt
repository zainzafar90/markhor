package local.markhor.mobile.app

import kotlinx.coroutines.awaitCancellation
import local.markhor.mobile.core.ApprovalDetail
import local.markhor.mobile.core.AskKind
import local.markhor.mobile.core.CardStatus
import local.markhor.mobile.core.CoreException
import local.markhor.mobile.core.InboxSnapshot
import local.markhor.mobile.core.QuestionDetail
import local.markhor.mobile.servers.ChatRef
import local.markhor.mobile.servers.ref

/* demo only: open a screen from adb extra */
fun sheetForScreen(screen: String?, inbox: InboxSnapshot): Sheet? {
    val asking = inbox.cards.filter { it.ask != null }
    val approvals = asking.filter { it.ask?.kind == AskKind.APPROVAL }.sortedBy { it.title }

    return when (screen) {
        "approval", "approval-scroll", "approval-failed", "approval-loading" -> approvals.firstOrNull()?.let { Sheet.Approval(it.ref()) }
        "approval-cap" -> approvals.lastOrNull()?.let { Sheet.Approval(it.ref()) }
        "question", "question-failed" -> asking.firstOrNull { it.ask?.kind == AskKind.QUESTION }?.let { Sheet.Question(it.ref()) }
        "stop" -> inbox.cards.firstOrNull { it.status == CardStatus.WORKING }?.let { Sheet.Stop(it.ref()) }
        "usage" -> Sheet.Usage
        "settings" -> Sheet.Settings
        "new-chat", "new-chat-picker", "new-chat-filled" -> Sheet.NewChat(screen)
        "peek" -> inbox.cards.firstOrNull { it.ask == null }?.let { Sheet.Peek(it.ref()) }
        else -> null
    }
}

/* summary that scrolls but stays under cap */
fun demoStretch(launch: Launch, detail: ApprovalDetail): ApprovalDetail {
    if (!launch.demo || launch.screen != "approval-scroll") {
        return detail
    }

    val extra = (1..40).joinToString("\n") { "cp fixtures/seed-$it.json build/seed-$it.json" }
    val summary = "${detail.summary}\n$extra"

    return detail.copy(summary = summary, summaryBytes = summary.length.toUInt())
}

/* demo only: hold or fail approval detail */
suspend fun demoApprovalGate(launch: Launch): Result<ApprovalDetail>? = when {
    !launch.demo -> null
    launch.screen == "approval-failed" -> Result.failure(CoreException.Offline("demo"))
    launch.screen == "approval-loading" -> awaitCancellation()
    else -> null
}

/* demo only: fail the question detail */
fun demoQuestionGate(launch: Launch): Result<QuestionDetail>? =
    if (launch.demo && launch.screen == "question-failed") Result.failure(CoreException.Offline("demo")) else null

private val demoTitles = listOf(
    "Dark mode toggle", "Regenerate the lockfile", "Pick a test runner", "Fix the flaky sync test",
    "Migrate the billing job", "Tidy the README", "Old spike on caching",
)

/* "chat-queue:4": fixture name, then demo chat number */
fun fixtureChat(screen: String?, inbox: InboxSnapshot): Pair<String, ChatRef>? {
    val (kind, number) = screen?.split(':', limit = 2)?.takeIf { it.size == 2 } ?: return null

    if (number == "gallery-demo" || number == "show-demo") {
        val anyCard = (inbox.cards + inbox.shelf).firstOrNull() ?: return null

        return kind to ChatRef(anyCard.ref().serverId, number)
    }

    val title = demoTitles.getOrNull((number.toIntOrNull() ?: return null) - 1) ?: return null
    val card = (inbox.cards + inbox.shelf).firstOrNull { it.title == title } ?: return null

    return if (kind.startsWith("chat")) kind to card.ref() else null
}
