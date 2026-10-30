package local.markhor.mobile.design

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import androidx.compose.foundation.background
import androidx.compose.foundation.border

enum class ButtonKind { Primary, Secondary }

/* primary is text on ground; accent never colours a button */
@Composable
fun ZButton(
    label: String,
    kind: ButtonKind,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
) {
    val colors = Design.colors
    val shape = RoundedCornerShape(Design.radii.button.dp)
    val fill = when {
        !enabled -> colors.raised
        kind == ButtonKind.Primary -> colors.text
        else -> colors.panel
    }
    val ink = when {
        !enabled -> colors.faint
        kind == ButtonKind.Primary -> colors.ground
        else -> colors.text
    }
    val edge = if (kind == ButtonKind.Secondary || !enabled) colors.strongLine else fill

    Box(
        modifier = modifier
            .defaultMinSize(minHeight = 48.dp)
            .clip(shape)
            .background(fill, shape)
            .border(1.dp, edge, shape)
            .clickable(enabled = enabled, role = Role.Button, onClick = onClick)
            .padding(horizontal = 18.dp),
        contentAlignment = Alignment.Center,
    ) {
        ZText(label, TextKind.BodyStrong, ink, maxLines = 1)
    }
}
