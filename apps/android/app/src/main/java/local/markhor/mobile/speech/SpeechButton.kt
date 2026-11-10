package local.markhor.mobile.speech

import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import local.markhor.mobile.design.ButtonKind
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZButton
import local.markhor.mobile.design.ZText

/* Read aloud / Stop reading; same slot every time */
@Composable
fun SpeechButton(text: String) {
    val reader = LocalSpeech.current ?: return
    val reading = reader.speaking == text
    val label = if (reading) "Stop reading" else "Read aloud"

    reader.failure?.let { ZText(it, TextKind.Meta, Design.colors.failed) }

    ZButton(label, ButtonKind.Secondary, { reader.toggle(text) }, Modifier.fillMaxWidth().semantics { contentDescription = if (reading) "Stop reading this message" else "Read this message aloud" })
}
