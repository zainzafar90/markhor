package local.markhor.mobile.chat

import local.markhor.mobile.core.ToolLine
import local.markhor.mobile.core.ToolStatus
import local.markhor.mobile.design.Icon

data class ToolGroupSummary(
    val heading: String,
    val current: String?,
    val failed: Boolean,
    val working: Boolean,
    val icon: Icon,
) {
    /* collapsed row text; state is read aloud with it */
    fun accessibleLabel(open: Boolean): String {
        val failure = if (failed && !heading.contains("failed")) "failed" else null

        return listOfNotNull(heading, current, failure, if (open) "expanded" else "collapsed").joinToString(", ")
    }
}

/* one step reads as its own words; a run keeps the count */
fun toolGroupSummary(heading: String, items: List<ToolLine>): ToolGroupSummary {
    val running = items.lastOrNull { it.status == ToolStatus.RUNNING }
    val single = items.singleOrNull()

    return ToolGroupSummary(
        heading = single?.let(::stepWords) ?: heading,
        current = if (single == null) running?.let(::stepWords) else null,
        failed = items.any { it.status == ToolStatus.FAILED },
        working = running != null,
        icon = stepIcon(items),
    )
}

/* one kind of step keeps its icon; anything else is a list */
fun stepIcon(items: List<ToolLine>): Icon {
    val kinds = items.map { StepKind.of(it.name) }.toSet()

    return when (kinds.singleOrNull()) {
        StepKind.Command -> Icon.Terminal
        StepKind.Read -> Icon.Eye
        StepKind.Edit -> Icon.Pencil
        else -> Icon.List
    }
}

fun headText(summary: ToolGroupSummary, open: Boolean): String =
    listOfNotNull(summary.heading, if (open) null else summary.current).joinToString(DotSeparator)
