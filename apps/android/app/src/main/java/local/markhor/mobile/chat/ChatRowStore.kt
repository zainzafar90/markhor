package local.markhor.mobile.chat

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import local.markhor.mobile.core.ChatRow

/* one state per row key, so only a changed row recomposes */
class ChatRowStore {
    private val states = HashMap<String, androidx.compose.runtime.MutableState<ChatRow>>()
    private var order by mutableStateOf<List<String>>(emptyList())

    val keys: List<String> get() = order

    fun get(key: String): ChatRow? = states[key]?.value

    fun reset(next: List<String>, fetch: (List<String>) -> List<ChatRow>) {
        states.keys.retainAll(next.toSet())
        put(fetch(next))
        order = next.filter { it in states }
    }

    fun apply(
        removed: List<String>,
        inserted: List<Pair<String, Int>>,
        updated: List<String>,
        fetch: (List<String>) -> List<ChatRow>,
    ) {
        val plan = planDelta(order, removed, inserted, updated)

        plan.drop.forEach { states.remove(it) }
        put(fetch(plan.fetch))
        order = plan.keys.filter { it in states }
    }

    private fun put(fetched: List<ChatRow>) {
        fetched.forEach { row ->
            val state = states[row.key]

            if (state == null) {
                states[row.key] = mutableStateOf(row)
            } else {
                state.value = row
            }
        }
    }
}
