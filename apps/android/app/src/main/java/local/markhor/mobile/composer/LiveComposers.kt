package local.markhor.mobile.composer

/* a layout switch shows one chat twice for a moment; both share its composer */
class LiveComposers<T : Any> {
    private class Held<T>(val value: T, var users: Int)

    private val held = HashMap<String, Held<T>>()

    fun acquire(id: String, adopt: (T) -> Unit, make: () -> T): T {
        val found = held[id]

        if (found != null) {
            found.users += 1
            adopt(found.value)

            return found.value
        }

        return make().also { held[id] = Held(it, 1) }
    }

    fun release(id: String) {
        val found = held[id] ?: return

        found.users -= 1

        if (found.users <= 0) {
            held.remove(id)
        }
    }
}
