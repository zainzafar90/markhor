package local.markhor.mobile.newchat

import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.unit.dp
import local.markhor.mobile.composer.ComposerField

@Composable
fun NewChatField(state: NewChatState) {
    var held by remember { mutableStateOf(TextFieldValue(state.text)) }
    val shown = if (held.text == state.text) held else TextFieldValue(state.text, TextRange(state.text.length))

    ComposerField(shown, "Describe a task or ask a question", { held = it; state.text = it.text }, {}, Modifier.fillMaxWidth().heightIn(min = 72.dp))
}
