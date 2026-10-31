package local.markhor.mobile.chat

/* applies deltas in the core's order */
data class DeltaPlan(val keys: List<String>, val fetch: List<String>, val drop: Set<String>)

fun planDelta(
    keys: List<String>,
    removed: List<String>,
    inserted: List<Pair<String, Int>>,
    updated: List<String>,
): DeltaPlan {
    val gone = removed.toSet()
    val next = keys.filterNot { it in gone }.toMutableList()

    inserted.sortedBy { it.second }.forEach { (key, index) ->
        if (key !in next) {
            next.add(index.coerceIn(0, next.size), key)
        }
    }

    return DeltaPlan(next, fetch = inserted.map { it.first } + updated, drop = gone)
}
