package local.zenro.mobile.composer

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch
import local.zenro.mobile.ask.Load
import local.zenro.mobile.ask.rememberLoad
import local.zenro.mobile.chat.ChatActions
import local.zenro.mobile.chat.ChatModel
import local.zenro.mobile.chat.ChatSheet
import local.zenro.mobile.chat.failureMessage
import local.zenro.mobile.core.ModelsView
import local.zenro.mobile.core.SettingsChange
import local.zenro.mobile.design.Design
import local.zenro.mobile.design.Haptic
import local.zenro.mobile.design.Icon
import local.zenro.mobile.design.LocalHaptics
import local.zenro.mobile.design.SheetHeader
import local.zenro.mobile.design.TextKind
import local.zenro.mobile.design.ZIcon
import local.zenro.mobile.design.ZSheet
import local.zenro.mobile.design.ZText

data class Choice(val label: String, val detail: String?, val selected: Boolean, val change: SettingsChange)

private fun change(model: String? = null, effort: String? = null, plan: Boolean? = null, permission: local.zenro.mobile.core.PermissionKind? = null) =
    SettingsChange(model, effort, permission, plan)

@Composable
fun ComposerSettingsSheet(kind: ChatSheet, chat: ChatModel, actions: ChatActions, onClose: () -> Unit) {
    val settings = chat.settings
    val models by rememberLoad(kind, { actions.models(settings.agent) }, ::failureMessage)

    when (kind) {
        ChatSheet.Model -> ChoiceSheet("Model", modelChoices(models, settings.model), models, actions, onClose)
        ChatSheet.Effort -> ChoiceSheet("Effort", effortChoices(models, settings.model, settings.effort), models, actions, onClose)
        ChatSheet.Permission -> ChoiceSheet("Permissions", settings.permissionOptions.map {
            Choice(it.label, it.detail, it.kind == settings.permission, change(permission = it.kind))
        }, null, actions, onClose)
        else -> ChoiceSheet("Plan mode", listOf(
            Choice("On", "Plan first, no edits until you approve", settings.plan, change(plan = true)),
            Choice("Off", null, !settings.plan, change(plan = false)),
        ), null, actions, onClose)
    }
}

private fun modelChoices(load: Load<ModelsView>, current: String): List<Choice> =
    (load as? Load.Ready)?.value?.models.orEmpty().map { Choice(it.label, if (it.isDefault) "Default" else null, it.id == current, change(model = it.id)) }

private fun effortChoices(load: Load<ModelsView>, model: String, current: String): List<Choice> =
    (load as? Load.Ready)?.value?.models.orEmpty().firstOrNull { it.id == model }?.efforts.orEmpty()
        .map { Choice(it, null, it == current, change(effort = it)) }

@Composable
private fun ChoiceSheet(title: String, choices: List<Choice>, load: Load<ModelsView>?, actions: ChatActions, onClose: () -> Unit) {
    val scope = rememberCoroutineScope()
    val haptics = LocalHaptics.current
    val colors = Design.colors

    ZSheet(onClose) {
        SheetHeader(title, (load as? Load.Ready)?.value?.problem, onClose)

        Column(Modifier.verticalScroll(rememberScrollState()).padding(bottom = 16.dp).navigationBarsPadding()) {
            if (load is Load.Loading) ZText("Loading…", TextKind.Body, colors.muted, Modifier.padding(20.dp))
            if (load is Load.Failed) ZText(load.message, TextKind.Body, colors.failed, Modifier.padding(20.dp))
            if (load is Load.Ready && choices.isEmpty()) ZText("This agent does not list options here.", TextKind.Body, colors.muted, Modifier.padding(20.dp))

            choices.forEach { choice ->
                ChoiceRow(choice) {
                    haptics.play(Haptic.Tick)
                    scope.launch { actions.apply(choice.change); onClose() }
                }
            }
        }
    }
}

@Composable
private fun ChoiceRow(choice: Choice, onClick: () -> Unit) {
    val colors = Design.colors

    Row(
        Modifier.fillMaxWidth().defaultMinSize(minHeight = 56.dp).clickable(role = Role.RadioButton, onClick = onClick).padding(horizontal = 20.dp, vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Column(Modifier.weight(1f)) {
            ZText(choice.label, TextKind.Body, colors.text)
            choice.detail?.let { ZText(it, TextKind.Meta, colors.muted) }
        }

        if (choice.selected) ZIcon(Icon.Check, colors.text)
    }
}
