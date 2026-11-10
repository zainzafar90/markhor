package local.markhor.mobile.files

/* keeps rows under Compose's width limit */
const val MAX_LINE_CHARS = 8_000

private const val LEAD_CHARS = 4

fun capLines(lines: List<String>): List<String> =
    if (lines.none { it.length > MAX_LINE_CHARS }) lines else lines.map { it.take(MAX_LINE_CHARS) }

fun hasCutLines(lines: List<String>): Boolean = lines.any { it.length > MAX_LINE_CHARS }

fun matchScrollPx(glyphPx: Float, start: Int, paddingPx: Float): Int =
    (glyphPx * (start - LEAD_CHARS) + paddingPx).coerceAtLeast(0f).toInt()
