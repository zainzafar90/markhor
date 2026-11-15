package local.markhor.mobile.design

import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.sp

enum class TextKind(val size: TextUnit, val line: TextUnit, val weight: FontWeight, val mono: Boolean) {
    Title(22.sp, 28.sp, FontWeight.SemiBold, false),
    Body(16.sp, 24.sp, FontWeight.Normal, false),
    ChatBody(17.sp, 26.sp, FontWeight.Normal, false),
    BodyStrong(16.sp, 24.sp, FontWeight.Medium, false),
    Card(15.sp, 21.sp, FontWeight.Medium, false),
    Meta(13.sp, 18.sp, FontWeight.Normal, false),
    MetaStrong(13.sp, 18.sp, FontWeight.Medium, false),
    Mono(13.sp, 20.sp, FontWeight.Normal, true),
    MonoMeta(12.sp, 16.sp, FontWeight.Normal, true),
    Caption(11.sp, 14.sp, FontWeight.Medium, false),
}

fun styleOf(kind: TextKind, color: Color): TextStyle = TextStyle(
    color = color,
    fontSize = kind.size,
    lineHeight = kind.line,
    fontWeight = kind.weight,
    fontFamily = if (kind.mono) FontFamily.Monospace else FontFamily.Default,
)

@Composable
fun ZText(
    text: String,
    kind: TextKind,
    color: Color,
    modifier: Modifier = Modifier,
    maxLines: Int = Int.MAX_VALUE,
) {
    BasicText(
        text = text,
        modifier = modifier,
        style = styleOf(kind, color),
        maxLines = maxLines,
        overflow = if (maxLines == Int.MAX_VALUE) TextOverflow.Clip else TextOverflow.Ellipsis,
    )
}
