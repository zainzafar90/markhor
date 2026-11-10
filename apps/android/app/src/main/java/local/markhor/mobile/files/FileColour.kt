package local.markhor.mobile.files

import androidx.compose.ui.text.AnnotatedString
import local.markhor.mobile.chat.codeAnnotated
import local.markhor.mobile.chat.codeSpans
import local.markhor.mobile.core.CodeSpan
import local.markhor.mobile.design.DesignColors
import local.markhor.mobile.diff.tabsToSpaces

fun fileLanguage(path: String): String? =
    path.substringAfterLast('/').substringAfterLast('.', "").ifEmpty { null }

/* colours the joined text once; spans may cross lines */
fun colouredLines(lines: List<String>, path: String, colors: DesignColors): List<AnnotatedString> {
    val plain = lines.map { tabsToSpaces(it) }
    val perLine = splitSpans(codeSpans(plain.joinToString("\n"), fileLanguage(path)), plain)

    return plain.mapIndexed { index, line -> codeAnnotated(line, perLine[index], colors) }
}

fun splitSpans(spans: List<CodeSpan>, lines: List<String>): List<List<CodeSpan>> {
    val result = List(lines.size) { mutableListOf<CodeSpan>() }
    var first = 0
    var lineStart = 0u

    lines.forEachIndexed { index, line ->
        val lineEnd = lineStart + line.length.toUInt()

        while (first < spans.size && spans[first].end <= lineStart) first += 1

        var next = first

        while (next < spans.size && spans[next].start < lineEnd) {
            val span = spans[next]

            result[index].add(CodeSpan(maxOf(span.start, lineStart) - lineStart, minOf(span.end, lineEnd) - lineStart, span.kind))
            next += 1
        }

        lineStart = lineEnd + 1u
    }

    return result
}
