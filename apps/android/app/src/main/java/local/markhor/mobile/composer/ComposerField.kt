package local.markhor.mobile.composer

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.text.input.KeyboardCapitalization
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText
import local.markhor.mobile.design.styleOf

/* bare field: the surface around it owns the box */
@Composable
fun ComposerField(text: String, hint: String, onText: (String) -> Unit, onFocus: (Boolean) -> Unit, modifier: Modifier = Modifier) {
    val colors = Design.colors

    Box(modifier) {
        if (text.isEmpty()) {
            ZText(hint, TextKind.Body, colors.faint, maxLines = 1)
        }

        BasicTextField(
            value = text,
            onValueChange = onText,
            modifier = Modifier.fillMaxWidth().onFocusChanged { onFocus(it.isFocused) },
            textStyle = styleOf(TextKind.Body, colors.text),
            cursorBrush = SolidColor(colors.text),
            minLines = 1,
            maxLines = 6,
            keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.None, autoCorrectEnabled = false),
        )
    }
}
