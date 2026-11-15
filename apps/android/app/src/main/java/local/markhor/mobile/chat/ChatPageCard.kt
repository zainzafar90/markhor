package local.markhor.mobile.chat

import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.FileCardFile
import local.markhor.mobile.design.ButtonKind
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZButton
import local.markhor.mobile.design.ZIcon
import local.markhor.mobile.design.ZText

fun pageCardLabel(file: FileCardFile): String = "Page ${file.name}, $PAGE_UNSUPPORTED_TEXT"

/* fixed height; playing needs a safe player this app lacks */
@Composable
fun ChatPageCard(file: FileCardFile) {
    val colors = Design.colors
    val shape = RoundedCornerShape(Design.radii.panel.dp)

    Row(
        Modifier.fillMaxWidth().height(72.dp).border(1.dp, colors.line, shape).padding(horizontal = 12.dp)
            .clearAndSetSemantics { contentDescription = pageCardLabel(file) },
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        ZIcon(Icon.Eye, colors.accent, size = 24.dp)

        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            ZText(file.name, TextKind.Card, colors.text, maxLines = 1)
            ZText(PAGE_UNSUPPORTED_TEXT, TextKind.Caption, colors.muted, maxLines = 1)
        }

        ZButton("Play", ButtonKind.Secondary, {}, Modifier.height(44.dp).padding(start = 4.dp), enabled = false)
    }
}
