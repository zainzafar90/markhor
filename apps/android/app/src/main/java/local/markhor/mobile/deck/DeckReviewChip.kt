package local.markhor.mobile.deck

import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText

/* looks like a button; the whole card is the 48dp target */
@Composable
fun ReviewChip() {
    val colors = Design.colors
    val shape = RoundedCornerShape(Design.radii.button.dp)

    ZText(
        "Review",
        TextKind.MetaStrong,
        colors.text,
        Modifier
            .background(colors.panel, shape)
            .border(1.dp, colors.strongLine, shape)
            .padding(horizontal = 12.dp, vertical = 5.dp),
    )
}
