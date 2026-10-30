package local.markhor.mobile.chat

import local.markhor.mobile.core.ListItem
import local.markhor.mobile.core.RichBlock
import local.markhor.mobile.core.InlineSpan

/* copy text: markdown-free, one paragraph per block */
fun plainText(blocks: List<RichBlock>): String = blocks.joinToString("\n\n") { blockText(it) }

private fun spansText(spans: List<InlineSpan>): String = spans.joinToString("") { it.text }

private fun blockText(block: RichBlock): String = when (block) {
    is RichBlock.Paragraph -> spansText(block.spans)
    is RichBlock.Heading -> spansText(block.spans)
    is RichBlock.Bullets -> block.items.mapIndexed { i, item -> itemText(block, i, item) }.joinToString("\n")
    is RichBlock.Code -> block.text
    is RichBlock.Quote -> plainText(block.blocks)
    is RichBlock.Table -> tableText(block)
    RichBlock.Rule -> "---"
}

private fun itemText(list: RichBlock.Bullets, index: Int, item: ListItem): String {
    val mark = when {
        item.checked != null -> if (item.checked == true) "[x]" else "[ ]"
        list.ordered -> "${(list.start ?: 1uL).toLong() + index}."
        else -> "-"
    }

    return "$mark ${plainText(item.blocks)}"
}

private fun tableText(table: RichBlock.Table): String =
    (listOf(table.header) + table.rows).joinToString("\n") { row -> row.joinToString("\t") { spansText(it.spans) } }
