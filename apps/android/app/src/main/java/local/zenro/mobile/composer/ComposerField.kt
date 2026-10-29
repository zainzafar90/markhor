package local.zenro.mobile.composer

import androidx.compose.foundation.background
import androidx.compose.foundation.border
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
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.unit.dp
import local.zenro.mobile.design.Design
import local.zenro.mobile.design.TextKind
import local.zenro.mobile.design.ZText
import local.zenro.mobile.design.styleOf

@Composable
fun ComposerField(text: String, onText: (String) -> Unit, modifier: Modifier = Modifier) {
    val colors = Design.colors
    val shape = RoundedCornerShape(Design.radii.composer.dp)

    Box(
        modifier.background(colors.card, shape).border(1.dp, colors.strongLine, shape)
            .defaultMinSize(minHeight = 48.dp).padding(horizontal = 14.dp, vertical = 12.dp),
    ) {
        if (text.isEmpty()) {
            ZText("Message", TextKind.Body, colors.faint)
        }

        BasicTextField(
            value = text,
            onValueChange = onText,
            modifier = Modifier.fillMaxWidth(),
            textStyle = styleOf(TextKind.Body, colors.text),
            cursorBrush = SolidColor(colors.text),
            minLines = 1,
            maxLines = 6,
            keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Sentences),
        )
    }
}
