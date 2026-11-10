package local.markhor.mobile.speech

import local.markhor.mobile.core.ListItem
import local.markhor.mobile.core.RichBlock

private val ADDRESS = Regex("""^[("'\[]*[a-zA-Z][a-zA-Z0-9+.-]*://\S*""")
private val MARKS = Regex("[*~`]")

/* spoken text: no code, marks or link addresses */
fun speechText(blocks: List<RichBlock>): String = blocks.mapNotNull(::blockSpeech).joinToString("\n\n").trim()

fun cleanSpeech(text: String): String =
    text.split(" ").joinToString(" ") { if (ADDRESS.containsMatchIn(it)) "a link" else it }.replace(MARKS, "")

private fun blockSpeech(block: RichBlock): String? {
    val text = when (block) {
        is RichBlock.Paragraph -> block.spans.joinToString("") { it.text }
        is RichBlock.Heading -> block.spans.joinToString("") { it.text }
        is RichBlock.Bullets -> block.items.joinToString("\n", transform = ::itemSpeech)
        is RichBlock.Quote -> block.blocks.mapNotNull(::blockSpeech).joinToString("\n")
        is RichBlock.Table -> (listOf(block.header) + block.rows).joinToString("\n") { row -> row.joinToString(", ") { c -> c.spans.joinToString("") { it.text } } }
        is RichBlock.Code, RichBlock.Rule -> return null
    }

    return cleanSpeech(text).trim().ifEmpty { null }
}

private fun itemSpeech(item: ListItem): String = item.blocks.mapNotNull(::blockSpeech).joinToString("\n")

/* engines refuse long input; split on paragraph then word */
fun speechChunks(text: String, max: Int): List<String> {
    require(max > 0) { "max must be positive" }

    return text.split("\n\n").flatMap { paragraph -> if (paragraph.length <= max) listOf(paragraph) else wordChunks(paragraph, max) }.filter { it.isNotBlank() }
}

private fun wordChunks(text: String, max: Int): List<String> {
    val chunks = mutableListOf<String>()
    val line = StringBuilder()

    for (word in text.split(" ").flatMap { it.chunked(max) }) {
        if (line.isNotEmpty() && line.length + 1 + word.length > max) {
            chunks += line.toString()
            line.clear()
        }

        if (line.isNotEmpty()) line.append(' ')
        line.append(word)
    }

    if (line.isNotEmpty()) chunks += line.toString()

    return chunks
}
