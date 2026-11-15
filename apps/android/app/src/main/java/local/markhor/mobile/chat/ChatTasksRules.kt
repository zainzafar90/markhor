package local.markhor.mobile.chat

import local.markhor.mobile.core.TaskKind

const val WakeupTaskId = "scheduled-wakeup"

fun kindWord(kind: TaskKind): String = when (kind) {
    TaskKind.COMMAND -> "Command"
    TaskKind.AGENT -> "Agent"
}

/* null when every running task is listed */
fun unlistedText(total: Int, listed: Int): String? = when (val hidden = total - listed) {
    in Int.MIN_VALUE..0 -> null
    1 -> "1 more task is not listed"
    else -> "$hidden more tasks are not listed"
}
