/* Derived from Zeron (MIT, © 2026 Wing) */
package local.zenro.mobile.ask

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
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
import local.zenro.mobile.core.CoreException
import local.zenro.mobile.core.QuestionDetail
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
fun AskQuestionSheet(model: ZenroModel, chatId: String, onClose: () -> Unit) {
    val load by rememberLoad(chatId, { model.questionDetail(chatId) }, ::describe)

    ZSheet(onClose) {
        when (val state = load) {
            Load.Loading -> {
                SheetHeader("Question", null, onClose)
                AskLoading()
            }
            is Load.Failed -> {
                SheetHeader("Question", null, onClose)
                AskFailure(state.message)
            }
            is Load.Ready -> QuestionBody(model, state.value, onClose)
        }
    }
}

private fun describe(error: Throwable): String =
    (error as? CoreException)?.let(::userText) ?: "Could not load this question."

@Composable
private fun QuestionBody(model: ZenroModel, detail: QuestionDetail, onClose: () -> Unit) {
    val scope = rememberCoroutineScope()
    val haptics = LocalHaptics.current
    var picks by remember { mutableStateOf<Picks>(emptyMap()) }
    var busy by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf<String?>(null) }

    fun send(work: suspend () -> Result<Unit>) {
        if (busy) {
            return
        }

        busy = true
        scope.launch {
            work().fold(
                onSuccess = {
                    haptics.play(Haptic.Tick)
                    onClose()
                },
                onFailure = {
                    error = describe(it)
                    busy = false
                },
            )
        }
    }

    SheetHeader(detail.chatTitle, contextLine(detail.projectName, agentLabel(detail.agent)), onClose)

    Column(
        Modifier.heightIn(max = 460.dp).verticalScroll(rememberScrollState()).padding(horizontal = 20.dp),
        verticalArrangement = Arrangement.spacedBy(20.dp),
    ) {
        detail.items.forEach { item ->
            AskQuestionItem(
                item = item,
                pick = picks[item.id] ?: Pick(),
                onOption = { picks = pickOption(picks, item, it) },
                onOther = { picks = typeOther(picks, item, it) },
            )
        }
    }

    Column(
        Modifier.padding(horizontal = 20.dp, vertical = 16.dp).navigationBarsPadding(),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        error?.let { ZText(it, TextKind.Meta, Design.colors.failed) }

        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            ZButton("Skip", ButtonKind.Secondary, { send { model.skipQuestion(detail.questionId) } }, Modifier.weight(1f), enabled = !busy)
            ZButton(
                "Answer",
                ButtonKind.Primary,
                { send { model.answerQuestion(detail.questionId, toAnswers(detail.items, picks)) } },
                Modifier.weight(1f),
                enabled = !busy && isComplete(detail.items, picks),
            )
        }
    }
}
