package local.markhor.mobile.ask

import androidx.compose.foundation.border
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText
import local.markhor.mobile.design.styleOf

@Composable
fun AskOtherField(value: String, enabled: Boolean = true, onChange: (String) -> Unit) {
    val colors = Design.colors
    val shape = RoundedCornerShape(Design.radii.card.dp)

    BasicTextField(
        value = value,
        onValueChange = onChange,
        readOnly = !enabled,
        textStyle = styleOf(TextKind.Body, colors.text),
        cursorBrush = SolidColor(colors.text),
        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
        modifier = Modifier
            .fillMaxWidth()
            .defaultMinSize(minHeight = 52.dp)
            .background(colors.ground, shape)
            .border(1.dp, colors.strongLine, shape),
        decorationBox = { inner ->
            Box(Modifier.padding(horizontal = 14.dp, vertical = 14.dp)) {
                if (value.isEmpty()) {
                    ZText("Other…", TextKind.Body, colors.faint)
                }

                inner()
            }
        },
    )
}
