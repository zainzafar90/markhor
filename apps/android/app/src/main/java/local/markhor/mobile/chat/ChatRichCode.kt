package local.markhor.mobile.chat

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.RichBlock
import androidx.compose.foundation.text.BasicText
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.LocalCodeFont
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText
import local.markhor.mobile.design.familyOf
import local.markhor.mobile.design.styleOf

@Composable
fun RichCode(block: RichBlock.Code) {
    val colors = Design.colors
    val shape = RoundedCornerShape(Design.radii.card.dp)
    val code = block.text.trimEnd('\n')
    val spans = remember(code, block.language) { codeSpans(code, block.language) }
    val styled = remember(code, spans, colors) { codeAnnotated(code, spans, colors) }

    Column(
        Modifier.fillMaxWidth().background(colors.card, shape).border(1.dp, colors.line, shape).padding(12.dp),
    ) {
        block.language?.takeIf { it.isNotBlank() }?.let { ZText(it, TextKind.MonoMeta, colors.faint) }
        Box(Modifier.horizontalScroll(rememberScrollState())) {
            BasicText(
                styled,
                style = styleOf(TextKind.Mono, colors.text).copy(fontFamily = familyOf(LocalCodeFont.current)),
            )
        }
    }
}

@Composable
fun RichQuote(block: RichBlock.Quote) {
    Row(Modifier.height(IntrinsicSize.Min)) {
        Spacer(Modifier.width(2.dp).fillMaxHeight().background(Design.colors.strongLine))
        RichBlocks(block.blocks, Modifier.padding(start = 12.dp))
    }
}

@Composable
fun RichRule() {
    Spacer(Modifier.fillMaxWidth().height(1.dp).background(Design.colors.line))
}
