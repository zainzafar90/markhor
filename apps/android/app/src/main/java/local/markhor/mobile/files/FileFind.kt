package local.markhor.mobile.files

data class FindMatch(val line: Int, val start: Int)

const val MAX_FIND_MATCHES = 5_000

/* widest row Compose can lay out, physical px */
const val MAX_ROW_PX = 262_142

fun findMatches(lines: List<String>, query: String): List<FindMatch> {
    if (query.isEmpty()) return emptyList()

    val found = ArrayList<FindMatch>()

    for ((index, line) in lines.withIndex()) {
        var from = line.indexOf(query, 0, ignoreCase = true)

        while (from >= 0 && found.size < MAX_FIND_MATCHES) {
            found.add(FindMatch(index, from))
            from = line.indexOf(query, from + query.length, ignoreCase = true)
        }

        if (found.size >= MAX_FIND_MATCHES) break
    }

    return found
}

fun nextMatch(current: Int, count: Int): Int = if (count == 0) 0 else (current + 1) % count

fun previousMatch(current: Int, count: Int): Int = if (count == 0) 0 else (current - 1 + count) % count

fun clampedRowPx(glyphPx: Float, chars: Int, paddingPx: Float): Int =
    (glyphPx * (chars + 2) + paddingPx).coerceIn(0f, MAX_ROW_PX.toFloat()).toInt()
