package local.markhor.mobile.ask

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.app.userText
import local.markhor.mobile.core.AllowBlock
import local.markhor.mobile.core.ApprovalDetail
import local.markhor.mobile.core.CoreException
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.LocalHaptics
import local.markhor.mobile.design.SheetHeader
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZSheet
import local.markhor.mobile.design.ZText
import local.markhor.mobile.design.agentLabel

/* title and project come from the card, so the sheet frames before detail loads */
@Composable
fun AskApprovalSheet(model: MarkhorModel, chatId: String, title: String, project: String?, approvalId: String?, onClose: () -> Unit) {
    var attempt by remember { mutableIntStateOf(0) }
    val load by rememberLoad(chatId to attempt, { model.approvalDetail(chatId) }, ::describe)
    val detail = (load as? Load.Ready)?.value
    val inbox by model.inbox.collectAsState()
    val reached = rememberReachedEnd(chatId to attempt)
    val decider = rememberApprovalDecider(model, chatId, approvalId, detail, LocalHaptics.current, rememberCoroutineScope(), onClose)

    ZSheet(onClose) {
        SheetHeader(detail?.chatTitle ?: title, contextLine(detail?.projectName ?: project, detail?.agent?.let(::agentLabel)), onClose)

        Column(
            Modifier.padding(horizontal = 20.dp).padding(bottom = 20.dp).navigationBarsPadding(),
            verticalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            when (val state = load) {
                Load.Loading -> ZText("Loading the command…", TextKind.Body, Design.colors.muted)
                is Load.Failed -> ZText(state.message, TextKind.Body, Design.colors.failed)
                is Load.Ready -> ApprovalSummary(state.value, reached, decider.error)
            }

            ApprovalButtons(
                allowShown = detail?.allowBlocked != AllowBlock.TOO_LONG,
                allowEnabled = detail != null && allowEnabled(detail.canAllow, detail.allowBlocked, reached.value, inbox.connection),
                busy = decider.busy,
                failed = load is Load.Failed,
                onRetry = { attempt += 1 },
                onDeny = { decider.decide(false) },
                onAllow = { decider.decide(true) },
            )
        }
    }
}

@Composable
private fun ApprovalSummary(detail: ApprovalDetail, reached: ReachedEnd, error: String?) {
    ZText(detail.toolName, TextKind.MetaStrong, Design.colors.muted)
    AskSummaryBox(detail.summary, reached.scroll)
    ApprovalNote(detail, reached.value, error)
}

private fun describe(error: Throwable): String =
    (error as? CoreException)?.let(::userText) ?: "Could not load this approval."
