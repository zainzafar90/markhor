package local.markhor.mobile.chat

data class GridCell(
    val index: Int,
    val x: Float,
    val y: Float,
    val width: Float,
    val height: Float,
    /* images beyond those shown */
    val hidden: Int,
)

data class GridPlan(val width: Float, val height: Float, val cells: List<GridCell>)

/* dp; the plan ignores loaded pictures */
object ImageGridLayout {
    const val GAP = 4f
    const val SINGLE_SIDE = 220f
    const val WIDEST = 300f
    const val MAX_SHOWN = 6
    const val DEFAULT_ASPECT = 4f / 3f
    const val MIN_ASPECT = 3f / 4f
    const val MAX_ASPECT = 16f / 9f

    fun plan(count: Int, width: Float, aspect: Float? = null): GridPlan {
        if (count <= 0 || width <= 0f) {
            return GridPlan(0f, 0f, emptyList())
        }

        return if (count == 1) single(width, aspect) else tiles(count, width)
    }

    fun shown(count: Int): Int = minOf(count, MAX_SHOWN)

    /* 1, 2, 3, then 2x2, then rows of three */
    fun columns(count: Int): Int = when (count) {
        1 -> 1
        2, 4 -> 2
        else -> 3
    }

    fun clamped(aspect: Float?): Float = (aspect ?: DEFAULT_ASPECT).coerceIn(MIN_ASPECT, MAX_ASPECT)

    private fun single(width: Float, aspect: Float?): GridPlan {
        val ratio = clamped(aspect)
        val longest = minOf(SINGLE_SIDE, width)
        val w = if (ratio >= 1f) longest else longest * ratio
        val h = if (ratio >= 1f) longest / ratio else longest

        return GridPlan(w, h, listOf(GridCell(0, 0f, 0f, w, h, 0)))
    }

    private fun tiles(count: Int, width: Float): GridPlan {
        val cols = columns(count)
        val shown = shown(count)
        val rows = (shown + cols - 1) / cols
        val total = minOf(width, WIDEST)
        val side = (total - GAP * (cols - 1)) / cols
        val cells = (0 until shown).map { index ->
            val hidden = if (index == MAX_SHOWN - 1) maxOf(count - MAX_SHOWN, 0) else 0

            GridCell(index, (index % cols) * (side + GAP), (index / cols) * (side + GAP), side, side, hidden)
        }

        return GridPlan(total, rows * side + (rows - 1) * GAP, cells)
    }
}

data class OuterCorners(val topStart: Boolean, val topEnd: Boolean, val bottomStart: Boolean, val bottomEnd: Boolean)

/* a corner is outer when no neighbour touches it */
fun outerCorners(index: Int, count: Int): OuterCorners {
    val cols = ImageGridLayout.columns(count)
    val shown = ImageGridLayout.shown(count)
    val row = index / cols
    val col = index % cols

    fun has(r: Int, c: Int) = r >= 0 && c >= 0 && c < cols && r * cols + c < shown

    return OuterCorners(
        topStart = !has(row - 1, col) && !has(row, col - 1),
        topEnd = !has(row - 1, col) && !has(row, col + 1),
        bottomStart = !has(row + 1, col) && !has(row, col - 1),
        bottomEnd = !has(row + 1, col) && !has(row, col + 1),
    )
}
