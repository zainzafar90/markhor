package local.markhor.mobile.design

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/* flat fill and a 1px line, never a shadow */
@Composable
fun Modifier.flatPanel(
    fill: Color = Design.colors.card,
    line: Color = Design.colors.line,
    radius: Dp = Design.radii.card.dp,
): Modifier {
    val shape = RoundedCornerShape(radius)

    return this.background(fill, shape).border(1.dp, line, shape)
}
