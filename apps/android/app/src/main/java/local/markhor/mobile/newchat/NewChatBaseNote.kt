package local.markhor.mobile.newchat

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.markhor.mobile.design.ButtonKind
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZButton
import local.markhor.mobile.design.ZText

/* why the new branch may be old */
@Composable
fun NewChatBaseNote(note: String, open: () -> Unit) {
    Column(
        Modifier.fillMaxWidth().navigationBarsPadding().padding(horizontal = 20.dp, vertical = 8.dp),
        verticalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        ZText("This branch may be out of date", TextKind.MetaStrong, Design.colors.text)
        ZText(note, TextKind.Body, Design.colors.muted)
        ZButton("Open chat", ButtonKind.Primary, open, Modifier.fillMaxWidth())
    }
}
