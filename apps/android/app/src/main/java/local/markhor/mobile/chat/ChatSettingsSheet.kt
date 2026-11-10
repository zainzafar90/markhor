/* Derived from Zeron (MIT, © 2026 Wing) */
package local.markhor.mobile.chat

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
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
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch
import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.app.client
import local.markhor.mobile.ask.Load
import local.markhor.mobile.ask.rememberLoad
import local.markhor.mobile.composer.ComposerChip
import local.markhor.mobile.composer.effortLabel
import local.markhor.mobile.core.CardStatus
import local.markhor.mobile.core.ModelsView
import local.markhor.mobile.core.OptionsChange
import local.markhor.mobile.core.SettingsChange
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Haptic
import local.markhor.mobile.design.LocalHaptics
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZSheet
import local.markhor.mobile.design.ZText
import local.markhor.mobile.servers.ChatRef

private enum class Page { Main, Effort, Permission }

/* Cancel discards; Done applies changed fields */
@Composable
fun ChatSettingsSheet(model: MarkhorModel, serverId: String, chat: ChatModel, actions: ChatActions, onClose: () -> Unit) {
    val settings = chat.settings
    val scope = rememberCoroutineScope()
    val haptics = LocalHaptics.current
    var draft by remember { mutableStateOf(draftOf(settings)) }
    var page by remember { mutableStateOf(Page.Main) }
    var failure by remember { mutableStateOf<String?>(null) }
    var picked by remember { mutableStateOf(currentPick(settings)) }
    val agents = remember(serverId) { pickRows(model.client(serverId)?.agents()?.map { it.agent }.orEmpty(), model.client(serverId)?.acpAgents().orEmpty(), settings) }
    val blocked = agentBlockReason(turnFacts(chat))
    val toggles = if (picked == currentPick(settings)) chat.handle.optionToggles(picked.agent, draft.model) else emptyList()
    val models by rememberLoad(picked, { loadPickModels(model, serverId, actions, picked) }, ::failureMessage)

    ZSheet(onClose) {
        SettingsHeader(page != Page.Main, onCancel = { if (page == Page.Main) onClose() else page = Page.Main }) {
            val change = changeOf(settings, draft)
            val options = optionsChangeOf(settings, toggles, draft)

            if (picked != currentPick(settings)) {
                scope.launch {
                    actions.switchAgent(picked.agent, picked.acp, switchModel(draft.model))
                        .onSuccess { haptics.play(Haptic.Tick); onClose() }
                        .onFailure { failure = failureMessage(it) }
                }
            } else if (change == null && options == null) {
                onClose()
            } else {
                scope.launch {
                    saveAll(actions, change, options)
                        .onSuccess { haptics.play(Haptic.Tick); onClose() }
                        .onFailure { failure = failureMessage(it) }
                }
            }
        }

        Column(Modifier.verticalScroll(rememberScrollState()).padding(horizontal = 16.dp).padding(bottom = 16.dp).navigationBarsPadding(), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            failure?.let { ZText(it, TextKind.Meta, Design.colors.failed) }

            when (page) {
                Page.Main -> {
                    if (showsAgents(agents)) {
                        ChatSettingsAgents(agents, picked, blocked) { next ->
                            picked = next
                            draft = draft.copy(model = if (next == currentPick(settings)) settings.model else "default")
                        }
                    }

                    ChatSettingsModels(picked.agent, picked.label, models, draft.model) { draft = draft.copy(model = it) }
                    ChatSettingsOptions(draft, efforts(models, draft.model), defaultEffort(models, draft.model), settings, onEffort = { page = Page.Effort }, onPermission = { page = Page.Permission }, toggles = toggles, onToggle = { draft = draft.copy(picked = draft.picked + (it.field to !shownToggle(it, draft))) }) { draft = draft.copy(plan = it) }
                    chat.header?.let { ChatResumeRow(model, ChatRef(serverId, it.conversationId)) }
                }
                Page.Effort -> ChoiceList("Reasoning", efforts(models, draft.model).map { Triple(effortLabel(it), null, it == draft.effort) }) { label ->
                    efforts(models, draft.model).firstOrNull { effortLabel(it) == label }?.let { draft = draft.copy(effort = it) }
                    page = Page.Main
                }
                Page.Permission -> ChoiceList("Permission", settings.permissionOptions.map { Triple(it.label, it.detail, it.kind == draft.permission) }) { label ->
                    settings.permissionOptions.firstOrNull { it.label == label }?.let { draft = draft.copy(permission = it.kind) }
                    page = Page.Main
                }
            }
        }
    }
}

/* the options call needs the revision the first call returns */
private suspend fun saveAll(actions: ChatActions, change: SettingsChange?, options: OptionsChange?): Result<Unit> {
    if (change != null) {
        actions.apply(change).onFailure { return Result.failure(it) }
    }

    return options?.let { actions.applyOptions(it).map { } } ?: Result.success(Unit)
}

private fun turnFacts(chat: ChatModel): TurnFacts {
    val composer = runCatching { chat.handle.composerState("", 0u) }.getOrNull()

    return TurnFacts(composer?.offline == true, composer?.running == true || chat.header?.status == CardStatus.NEEDS_YOU)
}

private fun efforts(load: Load<ModelsView>, model: String): List<String> {
    val options = (load as? Load.Ready)?.value?.models.orEmpty()
    val chosen = options.firstOrNull { isSelected(it, model) }

    return chosen?.efforts.orEmpty()
}

private fun defaultEffort(load: Load<ModelsView>, model: String): String? =
    (load as? Load.Ready)?.value?.models.orEmpty().firstOrNull { isSelected(it, model) }?.defaultEffort

@Composable
private fun SettingsHeader(sub: Boolean, onCancel: () -> Unit, onDone: () -> Unit) {
    Row(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 4.dp), verticalAlignment = Alignment.CenterVertically) {
        ComposerChip(if (sub) "Back" else "Cancel", onCancel)
        ZText("Chat settings", TextKind.BodyStrong, Design.colors.text, Modifier.weight(1f).padding(horizontal = 8.dp), maxLines = 1)
        ComposerChip("Done", onDone)
    }
}
