package local.markhor.mobile.chat

/* what a delta asks of the store, in the order the core defines */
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
