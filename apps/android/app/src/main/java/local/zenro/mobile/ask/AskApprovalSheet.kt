package local.zenro.mobile.ask

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch
import local.zenro.mobile.app.ZenroModel
import local.zenro.mobile.app.userText
import local.zenro.mobile.core.AllowBlock
import local.zenro.mobile.core.ApprovalDetail
import local.zenro.mobile.core.CoreException
import local.zenro.mobile.design.ButtonKind
import local.zenro.mobile.design.Design
import local.zenro.mobile.design.Haptic
import local.zenro.mobile.design.LocalHaptics
import local.zenro.mobile.design.SheetHeader
import local.zenro.mobile.design.TextKind
import local.zenro.mobile.design.ZButton
import local.zenro.mobile.design.ZSheet
import local.zenro.mobile.design.ZText
import local.zenro.mobile.design.agentLabel

@Composable
fun AskApprovalSheet(model: ZenroModel, chatId: String, onClose: () -> Unit) {
    val load by rememberLoad(chatId, { model.approvalDetail(chatId) }, ::describe)

    ZSheet(onClose) {
        when (val state = load) {
            Load.Loading -> {
                SheetHeader("Approval", null, onClose)
                AskLoading()
            }
            is Load.Failed -> {
                SheetHeader("Approval", null, onClose)
                AskFailure(state.message)
            }
            is Load.Ready -> ApprovalBody(model, state.value, onClose)
        }
    }
}

private fun describe(error: Throwable): String =
    (error as? CoreException)?.let(::userText) ?: "Could not load this approval."

@Composable
private fun ApprovalBody(model: ZenroModel, detail: ApprovalDetail, onClose: () -> Unit) {
    val inbox by model.inbox.collectAsState()
    val scope = rememberCoroutineScope()
    val haptics = LocalHaptics.current
    var busy by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf<String?>(null) }
    val reached = rememberReachedEnd(detail.approvalId)
    val allow = allowEnabled(detail.canAllow, detail.allowBlocked, reached.value, inbox.connection)

    fun decide(allowIt: Boolean) {
        if (busy) {
            return
        }

        busy = true
        scope.launch {
            model.decideApproval(detail.approvalId, allowIt).fold(
                onSuccess = {
                    haptics.play(if (allowIt) Haptic.Allow else Haptic.Deny)
                    onClose()
                },
                onFailure = {
                    error = describe(it)
                    busy = false

                    if (it is CoreException.NotPending) {
                        onClose()
                    }
                },
            )
        }
    }

    SheetHeader(detail.chatTitle, contextLine(detail.projectName, agentLabel(detail.agent)), onClose)

    Column(
        Modifier.padding(horizontal = 20.dp).padding(bottom = 20.dp).navigationBarsPadding(),
        verticalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        ZText(detail.toolName, TextKind.MetaStrong, Design.colors.muted)
        AskSummaryBox(detail.summary, reached.scroll)
        ApprovalNote(detail, reached.value, error)

        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            ZButton("Deny", ButtonKind.Secondary, { decide(false) }, Modifier.weight(1f), enabled = !busy)

            if (detail.allowBlocked != AllowBlock.TOO_LONG) {
                ZButton("Allow", ButtonKind.Primary, { decide(true) }, Modifier.weight(1f), enabled = allow && !busy)
            }
        }
    }
}
