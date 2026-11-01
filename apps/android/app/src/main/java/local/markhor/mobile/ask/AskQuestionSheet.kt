/* Derived from Zeron (MIT, © 2026 Wing) */
package local.markhor.mobile.ask

import local.markhor.mobile.app.bind
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.app.answerQuestion
import local.markhor.mobile.app.questionDetail
import local.markhor.mobile.app.skipQuestion
import local.markhor.mobile.app.userText
import local.markhor.mobile.core.CoreException
import local.markhor.mobile.core.InboxCard
import local.markhor.mobile.core.QuestionDetail
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.LocalHaptics
import local.markhor.mobile.design.SheetHeader
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZSheet
import local.markhor.mobile.design.ZText
import local.markhor.mobile.design.agentLabel
import local.markhor.mobile.servers.ChatRef

/* frame and Skip exist before detail loads */
@Composable
fun AskQuestionSheet(model: MarkhorModel, ref: ChatRef, card: InboxCard?, onClose: () -> Unit) {
    var attempt by remember { mutableIntStateOf(0) }
    val server = remember(ref) { model.bind(ref.serverId) }
    val load by rememberLoad(ref to attempt, { model.questionDetail(server, ref.chatId) }, ::describe)
    val detail = (load as? Load.Ready)?.value
    var picks by remember(attempt) { mutableStateOf<Picks>(emptyMap()) }
    val sender = rememberQuestionSender(model, LocalHaptics.current, rememberCoroutineScope(), onClose)
    val skipId = card?.ask?.questionId ?: detail?.questionId

    ZSheet(onClose) {
        SheetHeader(
            detail?.chatTitle ?: card?.title ?: "Question",
            contextLine(detail?.projectName ?: card?.projectName, detail?.agent?.let(::agentLabel)),
            onClose,
        )

        when (val state = load) {
            Load.Loading -> AskLoading()
            is Load.Failed -> AskFailure(state.message)
            is Load.Ready -> QuestionItems(state.value, picks) { picks = it }
        }

        QuestionButtons(
            sender = sender,
            canSkip = skipId != null,
            canAnswer = detail != null && isComplete(detail.items, picks),
            failed = load is Load.Failed,
            onRetry = { attempt += 1 },
            onSkip = { skipId?.let { id -> sender.send { model.skipQuestion(server, id) } } },
            onAnswer = { detail?.let { sender.send { model.answerQuestion(server, it.questionId, toAnswers(it.items, picks)) } } },
        )
    }
}

@Composable
private fun QuestionItems(detail: QuestionDetail, picks: Picks, onPicks: (Picks) -> Unit) {
    Column(
        Modifier.heightIn(max = 460.dp).verticalScroll(rememberScrollState()).padding(horizontal = 20.dp),
        verticalArrangement = Arrangement.spacedBy(20.dp),
    ) {
        detail.items.forEach { item ->
            AskQuestionItem(
                item = item,
                pick = picks[item.id] ?: Pick(),
                onOption = { onPicks(pickOption(picks, item, it)) },
                onOther = { onPicks(typeOther(picks, item, it)) },
            )
        }
    }
}

private fun describe(error: Throwable): String =
    (error as? CoreException)?.let(::userText) ?: "Could not load this question."

@Composable
fun QuestionError(text: String?) {
    if (text != null) {
        ZText(text, TextKind.Meta, Design.colors.failed)
    }
}
