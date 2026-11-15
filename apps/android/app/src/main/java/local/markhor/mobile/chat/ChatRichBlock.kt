package local.markhor.mobile.chat

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import local.markhor.mobile.core.RichBlock
import androidx.compose.ui.unit.dp
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind

@Composable
fun RichBlocks(blocks: List<RichBlock>, modifier: Modifier = Modifier) {
    Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        blocks.forEach { RichBlockView(it) }
    }
}

@Composable
fun RichBlockView(block: RichBlock) {
    val colors = Design.colors

    when (block) {
        is RichBlock.Paragraph -> RichText(block.spans, TextKind.ChatBody, colors.text)
        is RichBlock.Heading -> RichText(block.spans, headingKind(block.level), colors.text)
        is RichBlock.Bullets -> RichList(block)
        is RichBlock.Code -> RichCode(block)
        is RichBlock.Quote -> RichQuote(block)
        is RichBlock.Table -> RichTable(block)
        RichBlock.Rule -> RichRule()
    }
}

private fun headingKind(level: UByte): TextKind = if (level.toInt() <= 2) TextKind.Title else TextKind.BodyStrong
