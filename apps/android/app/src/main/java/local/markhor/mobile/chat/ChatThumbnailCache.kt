package local.markhor.mobile.chat

/* least recently used goes first once over budget */
class BoundedCache<V : Any>(private val maxCost: Long, private val costOf: (V) -> Long) {
    private val entries = LinkedHashMap<String, V>(16, 0.75f, true)
    private var total = 0L

    @Synchronized
    fun get(key: String): V? = entries[key]

    @Synchronized
    fun keys(): Set<String> = entries.keys.toSet()

    @Synchronized
    fun put(key: String, value: V) {
        entries.remove(key)?.let { total -= costOf(it) }
        entries[key] = value
        total += costOf(value)

        val oldest = entries.entries.iterator()

        while (total > maxCost && entries.size > 1 && oldest.hasNext()) {
            total -= costOf(oldest.next().value)
            oldest.remove()
        }
    }
}
