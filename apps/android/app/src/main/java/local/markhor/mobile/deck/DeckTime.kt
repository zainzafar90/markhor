package local.markhor.mobile.deck

private const val MINUTE = 60_000L
private const val HOUR = 60 * MINUTE
private const val DAY = 24 * HOUR

fun agoText(nowMs: Long, thenMs: Long): String {
    val gap = (nowMs - thenMs).coerceAtLeast(0)

    return when {
        gap < MINUTE -> "now"
        gap < HOUR -> "${gap / MINUTE}m"
        gap < DAY -> "${gap / HOUR}h"
        else -> "${gap / DAY}d"
    }
}
