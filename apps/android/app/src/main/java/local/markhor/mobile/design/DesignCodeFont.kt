package local.markhor.mobile.design

import android.graphics.Typeface
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.text.font.FontFamily

/* code blocks and inline code only */
enum class CodeFont(val label: String) {
    System("System mono"),
    Classic("Serif mono"),
}

val LocalCodeFont = staticCompositionLocalOf { CodeFont.System }

fun familyOf(font: CodeFont): FontFamily = when (font) {
    CodeFont.System -> FontFamily.Monospace
    CodeFont.Classic -> FontFamily(Typeface.create("serif-monospace", Typeface.NORMAL))
}
