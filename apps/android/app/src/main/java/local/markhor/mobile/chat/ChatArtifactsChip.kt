package local.markhor.mobile.chat

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.unit.dp
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZIcon
import local.markhor.mobile.design.ZText

/* quiet pill above the composer; hidden at zero */
@Composable
fun ChatArtifactsChip(count: Int, onClick: () -> Unit, modifier: Modifier = Modifier) {
    if (count < 1) {
        return
    }

    val colors = Design.colors
    val shape = RoundedCornerShape(Design.radii.chip.dp)

    Box(modifier.padding(start = 16.dp, bottom = 6.dp)) {
        Row(
            Modifier.defaultMinSize(minHeight = 44.dp).clip(shape)
                .clickable(role = Role.Button, onClick = onClick)
                .padding(vertical = 6.dp)
                .clearAndSetSemantics { contentDescription = chipLabel(count) },
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Row(
                Modifier.clip(shape).background(colors.ground, shape).border(1.dp, colors.strongLine, shape).padding(horizontal = 11.dp, vertical = 7.dp),
                horizontalArrangement = Arrangement.spacedBy(6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                ZIcon(Icon.Folder, colors.muted, size = 14.dp)
                ZText(chipTitle(count), TextKind.MetaStrong, colors.muted, maxLines = 1)
            }
        }
    }
}
