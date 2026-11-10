package local.markhor.mobile.chat

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import local.markhor.mobile.composer.shownEffort
import local.markhor.mobile.core.ChatSettingsView
import local.markhor.mobile.core.OptionToggle
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZIcon
import local.markhor.mobile.design.ZText

@Composable
fun ChatSettingsOptions(
    draft: SettingsDraft,
    efforts: List<String>,
    defaultEffort: String?,
    settings: ChatSettingsView,
    onEffort: () -> Unit,
    onPermission: () -> Unit,
    toggles: List<OptionToggle>,
    onToggle: (OptionToggle) -> Unit,
    onPlan: (Boolean) -> Unit,
) {
    val colors = Design.colors
    val permission = settings.permissionOptions.firstOrNull { it.kind == draft.permission }?.label ?: "Ask first"

    ZText("Options", TextKind.MetaStrong, colors.muted, Modifier.padding(start = 4.dp, top = 12.dp))

    Group {
        ValueRow("Reasoning", if (efforts.isEmpty()) "Not offered" else shownEffort(draft.effort, defaultEffort), efforts.isNotEmpty(), onEffort)
        ValueRow("Permission", permission, true, onPermission)
        ToggleRow("Plan", draft.plan) { onPlan(!draft.plan) }
        ChatSettingsToggleRows(toggles, draft, onToggle)
    }
}

@Composable
private fun ValueRow(title: String, value: String, enabled: Boolean, onClick: () -> Unit) {
    val colors = Design.colors

    Row(
        Modifier.fillMaxWidth().defaultMinSize(minHeight = 52.dp).clickable(enabled = enabled, role = Role.Button, onClick = onClick).padding(horizontal = 16.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        ZText(title, TextKind.Body, colors.text, Modifier.weight(1f))
        ZText(value, TextKind.Body, colors.muted, maxLines = 1)

        if (enabled) ZIcon(Icon.ChevronRight, colors.faint, size = 16.dp)
    }
}

@Composable
fun ToggleRow(title: String, on: Boolean, onClick: () -> Unit) {
    val colors = Design.colors

    Row(
        Modifier.fillMaxWidth().defaultMinSize(minHeight = 52.dp).clickable(role = Role.Switch, onClick = onClick).padding(horizontal = 16.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        ZText(title, TextKind.Body, colors.text, Modifier.weight(1f))

        Box(Modifier.size(width = 46.dp, height = 28.dp).background(if (on) colors.text else colors.raised, CircleShape).padding(3.dp)) {
            Box(Modifier.align(if (on) Alignment.CenterEnd else Alignment.CenterStart).size(22.dp).background(if (on) colors.ground else colors.faint, CircleShape))
        }
    }
}

/* label, detail, selected; the pick returns the label */
@Composable
fun ChoiceList(title: String, rows: List<Triple<String, String?, Boolean>>, onPick: (String) -> Unit) {
    val colors = Design.colors

    ZText(title, TextKind.MetaStrong, colors.muted, Modifier.padding(start = 4.dp, top = 8.dp))

    Group {
        rows.forEach { (label, detail, selected) ->
            Row(
                Modifier.fillMaxWidth().defaultMinSize(minHeight = 52.dp).clickable(role = Role.RadioButton) { onPick(label) }.padding(horizontal = 16.dp, vertical = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Column(Modifier.weight(1f)) {
                    ZText(label, TextKind.Body, colors.text)
                    detail?.let { ZText(it, TextKind.Meta, colors.muted) }
                }

                if (selected) ZIcon(Icon.Check, colors.text)
            }
        }
    }
}
