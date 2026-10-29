/* Derived from Zeron (MIT, © 2026 Wing) */
package local.zenro.mobile.composer

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.delay
import local.zenro.mobile.chat.ChatActions
import local.zenro.mobile.chat.ChatModel
import local.zenro.mobile.chat.ChatSheet
import local.zenro.mobile.core.SendMode
import local.zenro.mobile.design.Design
import local.zenro.mobile.design.Haptic
import local.zenro.mobile.design.LocalHaptics
import local.zenro.mobile.design.TextKind
import local.zenro.mobile.design.ZText

@Composable
fun ComposerBar(chat: ChatModel, model: ComposerModel, actions: ChatActions, onSheet: (ChatSheet) -> Unit) {
    val colors = Design.colors
    val haptics = LocalHaptics.current
    val scope = rememberCoroutineScope()
    val ready = model.staged.count { it.id != null }
    val state = remember(chat.composerTick, model.text, ready) { model.state() }

    LaunchedEffect(model.text) {
        delay(400)
        actions.saveDraft(model.text)
    }

    Column(Modifier.fillMaxWidth().background(colors.ground), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Spacer(Modifier.fillMaxWidth().height(1.dp).background(colors.line))

        state?.let { ComposerQueued(it.queued, { id, action -> scope.launchResolve(actions, id, action) }, { id -> scope.launchSendNow(actions, id, expectedRunId(it, SendMode.QUEUE)) }) }

        if (model.staged.isNotEmpty()) {
            ComposerStagedRow(model, actions)
        }

        model.error?.let { ZText(it, TextKind.Meta, colors.failed, Modifier.padding(horizontal = 16.dp)) }

        if (state?.running == true) {
            ComposerModeRow(model, state) { state.stopRunId?.let { id -> onSheet(ChatSheet.Stop(id)) } }
        } else if (model.text.isEmpty() && model.staged.isEmpty()) {
            ComposerQuickChips(model, state) { haptics.play(Haptic.Allow) }
        }

        Row(Modifier.padding(horizontal = 4.dp), verticalAlignment = Alignment.Bottom, horizontalArrangement = Arrangement.spacedBy(2.dp)) {
            ComposerAttachButton(model, actions)
            ComposerField(model.text, { model.text = it; model.error = null }, Modifier.weight(1f))
            ComposerSendButton(model, state) { haptics.play(Haptic.Allow) }
        }

        ComposerFooter(chat, actions, onSheet)
    }
}
