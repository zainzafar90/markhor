package local.markhor.mobile.newchat

import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.markhor.mobile.composer.ComposerField
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.flatPanel

/* the composer's field on a panel with the composer radius */
@Composable
fun NewChatField(state: NewChatState) {
    Box(
        Modifier
            .fillMaxWidth()
            .heightIn(min = 120.dp)
            .flatPanel(Design.colors.ground, Design.colors.line, Design.radii.composer.dp)
            .padding(14.dp),
    ) {
        ComposerField(state.text, "Message", { state.text = it }, {})
    }
}
