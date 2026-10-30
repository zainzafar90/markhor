package local.markhor.mobile.composer

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import androidx.compose.foundation.layout.Box
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText

@Composable
fun ComposerChip(label: String, onClick: (() -> Unit)?, modifier: Modifier = Modifier, tone: Color? = null) {
    val colors = Design.colors
    val shape = RoundedCornerShape(Design.radii.chip.dp)
    val tap = if (onClick != null) Modifier.clickable(role = Role.Button, onClick = onClick) else Modifier

    Box(
        modifier.defaultMinSize(minHeight = 36.dp).clip(shape).background(colors.panel, shape)
            .border(1.dp, colors.line, shape).then(tap).padding(horizontal = 12.dp),
        contentAlignment = Alignment.Center,
    ) {
        ZText(label, TextKind.MetaStrong, tone ?: if (onClick != null) colors.text else colors.faint, maxLines = 1)
    }
}
