package local.zenro.mobile.composer

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import local.zenro.mobile.core.AgentKind
import local.zenro.mobile.core.SendMode
import local.zenro.mobile.design.AgentMark
import local.zenro.mobile.design.Design
import local.zenro.mobile.design.Icon
import local.zenro.mobile.design.TextKind
import local.zenro.mobile.design.ZIcon
import local.zenro.mobile.design.ZText

/* agent mark, the model's real label, chevron; opens chat settings */
@Composable
fun ComposerModelChip(agent: AgentKind, label: String, enabled: Boolean, onClick: () -> Unit, modifier: Modifier = Modifier) {
    val colors = Design.colors

    Row(
        modifier.defaultMinSize(minHeight = 40.dp).clip(androidx.compose.foundation.shape.RoundedCornerShape(Design.radii.chip.dp))
            .clickable(enabled = enabled, role = Role.Button, onClick = onClick).padding(horizontal = 6.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        AgentMark(agent)
        ZText(label, TextKind.MetaStrong, colors.text, Modifier.widthIn(max = 180.dp), maxLines = 1)
        ZIcon(Icon.ChevronDown, colors.muted, size = 14.dp)
    }
}

/* Queue is the default; Steer only when the core says Ready */
@Composable
fun ComposerModeChip(picked: SendMode, steerReady: Boolean, onToggle: () -> Unit) {
    ComposerChip(if (picked == SendMode.STEER) "Steer" else "Queue", onToggle.takeIf { steerReady }, tone = Design.colors.text)
}
