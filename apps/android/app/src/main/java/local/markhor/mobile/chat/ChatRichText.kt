package local.markhor.mobile.chat

import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.LinkAnnotation
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextLinkStyles
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.withLink
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import local.markhor.mobile.core.InlineSpan
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.LocalCodeFont
import local.markhor.mobile.design.familyOf
import local.markhor.mobile.design.styleOf

data class RichInk(val link: Color, val codeBackground: Color, val code: FontFamily = FontFamily.Monospace)

fun annotate(spans: List<InlineSpan>, ink: RichInk): AnnotatedString = buildAnnotatedString {
    spans.forEach { span ->
        val link = span.link

        if (link == null) {
            withStyle(styleOf(span, ink)) { append(span.text) }
        } else {
            withLink(LinkAnnotation.Url(link, TextLinkStyles(SpanStyle(color = ink.link, textDecoration = TextDecoration.Underline)))) {
                withStyle(styleOf(span, ink)) { append(span.text) }
            }
        }
    }
}

private fun styleOf(span: InlineSpan, ink: RichInk): SpanStyle = SpanStyle(
    fontWeight = if (span.bold) FontWeight.SemiBold else null,
    fontStyle = if (span.italic) FontStyle.Italic else null,
    textDecoration = if (span.strike) TextDecoration.LineThrough else null,
    fontFamily = if (span.code) ink.code else null,
    background = if (span.code) ink.codeBackground else Color.Unspecified,
)

@Composable
fun RichText(spans: List<InlineSpan>, kind: TextKind, color: Color, modifier: Modifier = Modifier) {
    val colors = Design.colors
    val ink = RichInk(colors.accent, colors.raised, familyOf(LocalCodeFont.current))
    val text = remember(spans, ink) { annotate(spans, ink) }

    BasicText(text, modifier, style = styleOf(kind, color))
}
