package local.markhor.mobile.ask

import local.markhor.mobile.core.AnswerInput
import local.markhor.mobile.core.QuestionItem

const val OtherLimit = 2000

data class Pick(val labels: List<String> = emptyList(), val other: String = "")

typealias Picks = Map<String, Pick>

fun pickOption(picks: Picks, item: QuestionItem, label: String): Picks {
    val now = picks[item.id] ?: Pick()
    val labels = when {
        label in now.labels -> now.labels - label
        item.multiSelect -> now.labels + label
        else -> listOf(label)
    }
    val other = if (item.multiSelect) now.other else ""

    return picks + (item.id to Pick(labels, other))
}

fun typeOther(picks: Picks, item: QuestionItem, text: String): Picks {
    val now = picks[item.id] ?: Pick()
    val labels = if (item.multiSelect) now.labels else emptyList()

    return picks + (item.id to Pick(labels, text.take(OtherLimit)))
}

private fun answered(pick: Pick?): Boolean = pick != null && (pick.labels.isNotEmpty() || pick.other.isNotBlank())

fun isComplete(items: List<QuestionItem>, picks: Picks): Boolean = items.all { answered(picks[it.id]) }

fun toAnswers(items: List<QuestionItem>, picks: Picks): List<AnswerInput> = items.map { item ->
    val pick = picks[item.id] ?: Pick()

    AnswerInput(item.id, pick.labels, pick.other.trim().ifEmpty { null })
}
