package local.markhor.mobile.composer

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.ClosingBox
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText

/* recap, question and up to two replies */
@Composable
fun ComposerClosingBox(closing: ClosingBox, reply: (String, Int) -> Unit, modifier: Modifier = Modifier) {
    val colors = Design.colors
    val shape = RoundedCornerShape(Design.radii.composer.dp)

    Column(
        modifier.fillMaxWidth().background(colors.panel, shape).border(1.dp, colors.line, shape).padding(12.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        ZText(closing.recap, TextKind.Meta, colors.muted)
        closing.question?.let { ZText(it, TextKind.BodyStrong, colors.text) }

        if (closing.replies.isNotEmpty()) {
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                closing.replies.forEachIndexed { index, item ->
                    ComposerChip(item.text, { reply(closing.blockId, index) }, Modifier.weight(1f))
                }
            }
        }
    }
}
