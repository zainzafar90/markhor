package local.markhor.mobile.chat

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import local.markhor.mobile.core.CodeKind
import local.markhor.mobile.core.CodeSpan
import local.markhor.mobile.core.colourCode
import local.markhor.mobile.design.DesignColors

/* span offsets are UTF-16, which is what Kotlin strings count */
fun codeSpans(code: String, language: String?): List<CodeSpan> = colourCode(code, language)

fun codeAnnotated(code: String, spans: List<CodeSpan>, colors: DesignColors): AnnotatedString =
    buildAnnotatedString {
        append(code)
        for (span in spans) {
            val start = span.start.toInt()
            val end = span.end.toInt()

            if (start < end && end <= code.length) {
                addStyle(SpanStyle(color = codeColor(span.kind, colors)), start, end)
            }
        }
    }

private fun codeColor(kind: CodeKind, colors: DesignColors): Color = when (kind) {
    CodeKind.KEYWORD -> colors.accent
    CodeKind.STRING, CodeKind.ADDED -> colors.done
    CodeKind.COMMENT -> colors.faint
    CodeKind.NUMBER -> colors.needsYou
    CodeKind.REMOVED -> colors.failed
}
