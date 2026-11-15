package local.markhor.mobile.composer

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText

/* one quiet line above the card, under the closing box */
@Composable
fun ComposerCacheNotice(text: String, onCompact: () -> Unit, onDismiss: () -> Unit, modifier: Modifier = Modifier) {
    val colors = Design.colors

    Column(modifier.fillMaxWidth().padding(horizontal = 20.dp), verticalArrangement = Arrangement.spacedBy(2.dp)) {
        ZText(text, TextKind.Meta, colors.muted, maxLines = 3)

        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
            NoticeAction("Compact first", colors.accent, onCompact, Modifier)
            NoticeAction("Dismiss", colors.muted, onDismiss, Modifier.semantics { contentDescription = "Dismiss cache notice" })
        }
    }
}

@Composable
private fun NoticeAction(label: String, tone: androidx.compose.ui.graphics.Color, onClick: () -> Unit, modifier: Modifier) {
    ZText(label, TextKind.MetaStrong, tone, modifier.defaultMinSize(minHeight = 44.dp, minWidth = 44.dp).clickable(role = Role.Button, onClick = onClick).padding(vertical = 13.dp), maxLines = 1)
}
