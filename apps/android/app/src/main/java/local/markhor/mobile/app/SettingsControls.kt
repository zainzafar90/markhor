package local.markhor.mobile.app

import androidx.compose.foundation.background
import androidx.compose.foundation.border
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
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.unit.dp
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZIcon
import local.markhor.mobile.design.ZText
import local.markhor.mobile.design.flatPanel

@Composable
fun SettingsGroup(title: String, content: @Composable () -> Unit) {
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        ZText(title, TextKind.MetaStrong, Design.colors.muted, Modifier.padding(start = 4.dp))
        Column(Modifier.fillMaxWidth().flatPanel().padding(vertical = 4.dp)) { content() }
    }
}

@Composable
fun ValueRow(label: String, value: String) {
    val colors = Design.colors

    Row(Modifier.fillMaxWidth().defaultMinSize(minHeight = 48.dp).padding(horizontal = 14.dp), verticalAlignment = Alignment.CenterVertically) {
        ZText(label, TextKind.Body, colors.text, Modifier.weight(1f))
        ZText(value, TextKind.Mono, colors.muted, maxLines = 1)
    }
}

@Composable
fun LinkRow(label: String, onClick: () -> Unit) {
    val colors = Design.colors

    Row(
        Modifier.fillMaxWidth().defaultMinSize(minHeight = 48.dp).clickable(role = Role.Button, onClick = onClick).padding(horizontal = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        ZText(label, TextKind.Body, colors.text, Modifier.weight(1f))
        ZIcon(Icon.ChevronRight, colors.faint, size = 18.dp)
    }
}

@Composable
fun <T> SegmentedRow(label: String, options: List<T>, selected: T, title: (T) -> String, onPick: (T) -> Unit) {
    val colors = Design.colors
    val shape = RoundedCornerShape(Design.radii.button.dp)

    Column(Modifier.padding(horizontal = 14.dp, vertical = 8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        ZText(label, TextKind.Body, colors.text)

        Row(Modifier.fillMaxWidth().border(1.dp, colors.strongLine, shape).clip(shape)) {
            options.forEach { option ->
                val on = option == selected

                Box(
                    Modifier
                        .weight(1f)
                        .defaultMinSize(minHeight = 44.dp)
                        .background(if (on) colors.text else colors.panel)
                        .clickable(role = Role.RadioButton) { onPick(option) }
                        .semantics { this.selected = on },
                    contentAlignment = Alignment.Center,
                ) {
                    ZText(title(option), TextKind.MetaStrong, if (on) colors.ground else colors.text, maxLines = 1)
                }
            }
        }
    }
}

@Composable
fun ToggleRow(label: String, on: Boolean, onChange: (Boolean) -> Unit) {
    val colors = Design.colors

    Row(
        Modifier
            .fillMaxWidth()
            .defaultMinSize(minHeight = 48.dp)
            .clickable(role = Role.Switch) { onChange(!on) }
            .semantics { stateDescription = if (on) "On" else "Off" }
            .padding(horizontal = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        ZText(label, TextKind.Body, colors.text, Modifier.weight(1f))

        SwitchTrack(on)
    }
}

@Composable
fun SwitchTrack(on: Boolean) {
    val colors = Design.colors

    Box(
        Modifier.size(width = 44.dp, height = 26.dp).background(if (on) colors.text else colors.raised, CircleShape).border(1.dp, colors.strongLine, CircleShape).padding(3.dp),
        contentAlignment = if (on) Alignment.CenterEnd else Alignment.CenterStart,
    ) {
        Box(Modifier.size(18.dp).background(if (on) colors.ground else colors.faint, CircleShape))
    }
}
