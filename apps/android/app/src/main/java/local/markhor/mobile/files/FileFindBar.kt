package local.markhor.mobile.files

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.rotate
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZIcon
import local.markhor.mobile.design.ZText
import local.markhor.mobile.design.styleOf

fun findCountText(query: String, count: Int, active: Int): String = when {
    query.isEmpty() -> ""
    count == 0 -> "No matches"
    else -> "${active + 1} of $count"
}

@Composable
fun FileFindBar(
    query: String,
    count: Int,
    active: Int,
    onQuery: (String) -> Unit,
    onNext: () -> Unit,
    onPrevious: () -> Unit,
) {
    val colors = Design.colors
    val shape = RoundedCornerShape(Design.radii.card.dp)

    Row(
        Modifier.fillMaxWidth().padding(horizontal = 20.dp, vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        BasicTextField(
            value = query,
            onValueChange = onQuery,
            singleLine = true,
            textStyle = styleOf(TextKind.Body, colors.text),
            cursorBrush = SolidColor(colors.text),
            keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
            modifier = Modifier.weight(1f).background(colors.ground, shape).border(1.dp, colors.strongLine, shape),
            decorationBox = { inner ->
                Box(Modifier.padding(horizontal = 12.dp, vertical = 10.dp)) {
                    if (query.isEmpty()) ZText("Find in file", TextKind.Body, colors.faint)

                    inner()
                }
            },
        )
        ZText(findCountText(query, count, active), TextKind.Meta, colors.muted, maxLines = 1)
        StepButton(Modifier.rotate(180f), "Previous match", onPrevious)
        StepButton(Modifier, "Next match", onNext)
    }
}

@Composable
private fun StepButton(modifier: Modifier, label: String, onClick: () -> Unit) {
    Box(Modifier.size(40.dp).clickable(onClickLabel = label, onClick = onClick), contentAlignment = Alignment.Center) {
        ZIcon(Icon.ChevronDown, Design.colors.text, modifier, size = 18.dp)
    }
}
