/* Derived from Zeron (MIT, © 2026 Wing) */
package local.markhor.mobile.composer

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.delay
import local.markhor.mobile.chat.ChatActions
import local.markhor.mobile.chat.ChatModel
import local.markhor.mobile.chat.ChatSheet
import local.markhor.mobile.core.RowBody
import local.markhor.mobile.core.mentionChips
import local.markhor.mobile.core.SendMode
import local.markhor.mobile.core.SteerAvailability
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Haptic
import local.markhor.mobile.design.LocalHaptics
import local.markhor.mobile.core.cacheNotice
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText

@Composable
fun ComposerBar(chat: ChatModel, model: ComposerModel, actions: ChatActions, onSheet: (ChatSheet) -> Unit) {
    val colors = Design.colors
    val haptics = LocalHaptics.current
    var focused by remember { mutableStateOf(false) }
    val ready = model.staged.count { it.id != null }
    val state = remember(chat.composerTick, model.text, ready) { model.state() }
    val draftProblem = remember(chat.composerTick) { model.draftProblem() }
    val settings = chat.settings
    val running = state?.running == true
    val picked = chosenMode(model, state)
    val hasContent = model.text.isNotBlank() || model.staged.isNotEmpty()
    val hasMentions = remember(model.text) { mentionChips(model.text).isNotEmpty() }
    val expanded = composerExpanded(focused, model.text, model.staged.size)
    val lastEnd = (chat.keys.lastOrNull()?.let { chat.row(it)?.body } as? RowBody.RunEnd)?.kind
    val afterRun = quickReplyOffered(lastEnd, chat.header?.status)
    val stopId = state?.stopRunId
    val onSent = { haptics.play(Haptic.Allow) }
    var editingId by rememberSaveable { mutableStateOf<String?>(null) }
    val editing = state?.queued?.firstOrNull { it.commandId == editingId }
    val suggest = rememberSuggest(model.value, actions)
    val dictate = rememberDictationControl(model)

    LaunchedEffect(model.text) {
        delay(400)
        actions.saveDraft(model.text)
    }

    Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
        ComposerSuggestions(suggest.result) { dictate.stop(); suggest.pick(it)?.let(model::change) }
        editing?.let { ComposerQueueEdit(it, { editingId = null }) { id, text -> model.editQueued(id, text) } }
        state?.let { ComposerQueued(it.queued, { id, action -> model.resolve(id, action) }, { id -> model.sendNow(id, expectedRunId(it, SendMode.QUEUE)) }, model::edit, { editingId = it.commandId }) }

        state?.closing?.let { closing -> ComposerClosingBox(closing, { id, index -> model.closingReply(id, index) }, Modifier.padding(horizontal = 12.dp)) }

        cacheLine(chat)?.let { ComposerCacheNotice(it, model::compactFirst, model::dismissCacheNotice) }

        model.holding?.let { ZText(HeldText, TextKind.Meta, colors.muted, Modifier.fillMaxWidth().padding(horizontal = 20.dp)) }

        state?.blockedReason?.let { ZText(it, TextKind.Meta, colors.needsYou, Modifier.fillMaxWidth().padding(horizontal = 20.dp)) }

        if (state?.savedUnreadable == true) {
            ZText(
                "Set them aside and keep sending",
                TextKind.Meta,
                colors.accent,
                Modifier.fillMaxWidth().clickable(role = Role.Button) { model.setAsideSaved() }.padding(horizontal = 20.dp, vertical = 8.dp),
            )
        }

        draftProblem?.let { ZText("Drafts are not being saved on this phone.", TextKind.Meta, colors.faint, Modifier.fillMaxWidth().padding(horizontal = 20.dp)) }

        model.error?.let { ZText(it, TextKind.Meta, colors.failed, Modifier.fillMaxWidth().padding(horizontal = 20.dp)) }

        ComposerSurface(
            expanded = expanded,
            top = {
                if (quickChipsVisible(focused, model.text, model.staged.size, running, afterRun)) {
                    ComposerQuickChips(model, state, onSent)
                }

                if (hasMentions) {
                    ComposerMentionRow(model, dictate::stop)
                }

                if (model.staged.isNotEmpty()) {
                    ComposerStagedRow(model, actions)
                }
            },
            leading = { ComposerAttachButton(model, actions) },
            field = { modifier ->
                ComposerField(model.value, hintFor(running, picked, state?.steer), { if (it.text != model.text) dictate.stop(); model.change(it); model.error = null }, { focused = it }, modifier)
            },
            controls = {
                ComposerModelChip(settings.agent, chipLabel(settings.modelLabel, settings.agent), settings.canChange, { onSheet(ChatSheet.Settings) })

                if (running) {
                    ComposerModeChip(picked, state?.let(::steerReady) == true) {
                        model.mode = if (picked == SendMode.STEER) SendMode.QUEUE else SendMode.STEER
                    }
                }
            },
            action = {
                ComposerMicButton(dictate)

                if (showsStop(running, hasContent, stopId)) {
                    ComposerActionButton(ActionKind.Stop, true) { stopId?.let { onSheet(ChatSheet.Stop(it)) } }
                } else {
                    ComposerActionButton(ActionKind.Send, state?.canSend == true && hasContent && !model.busy && !model.recovering) { dictate.stop(); model.send(picked, onSent) }
                }
            },
        )
    }
}

private fun cacheLine(chat: ChatModel): String? = chat.header?.let {
    cacheNotice(it.agent, it.lastModelAt, it.contextTokens, System.currentTimeMillis(), chat.cacheDismissedFor, null)?.text
}

private fun hintFor(running: Boolean, picked: SendMode, steer: SteerAvailability?): String = when {
    running && picked == SendMode.QUEUE && steer is SteerAvailability.Off -> steer.reason
    running -> "Queue a message"
    else -> "Message"
}
