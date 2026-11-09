package local.markhor.mobile.newchat

import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.markhor.mobile.composer.ComposerField

@Composable
fun NewChatField(state: NewChatState) {
    ComposerField(state.text, "Describe a task or ask a question", { state.text = it }, {}, Modifier.fillMaxWidth().heightIn(min = 72.dp))
}
