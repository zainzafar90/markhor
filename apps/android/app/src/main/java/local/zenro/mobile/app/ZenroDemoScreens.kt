package local.zenro.mobile.app

import local.zenro.mobile.core.ApprovalDetail
import local.zenro.mobile.core.AskKind
import local.zenro.mobile.core.InboxSnapshot

/* demo-only: open a screen straight from an adb extra */
fun sheetForScreen(screen: String?, inbox: InboxSnapshot): Sheet? {
    val asking = inbox.cards.filter { it.ask != null }
    val approvals = asking.filter { it.ask?.kind == AskKind.APPROVAL }.sortedBy { it.title }

    return when (screen) {
        "approval", "approval-scroll" -> approvals.firstOrNull()?.let { Sheet.Approval(it.id) }
        "approval-cap" -> approvals.lastOrNull()?.let { Sheet.Approval(it.id) }
        "question" -> asking.firstOrNull { it.ask?.kind == AskKind.QUESTION }?.let { Sheet.Question(it.id) }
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
