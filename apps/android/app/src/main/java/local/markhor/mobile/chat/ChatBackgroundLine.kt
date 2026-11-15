package local.markhor.mobile.chat

const val DotSeparator = " · "

fun runningTasksText(count: Int): String =
    if (count == 1) "1 running task" else "$count running tasks"

/* running tasks and the wake-up, on one line */
fun backgroundLineText(running: Int, wakeupLabel: String?): String? {
    val parts = listOfNotNull(if (running > 0) runningTasksText(running) else null, wakeupLabel)

    return if (parts.isEmpty()) null else parts.joinToString(DotSeparator)
}
