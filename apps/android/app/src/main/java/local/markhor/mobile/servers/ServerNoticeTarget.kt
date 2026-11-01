package local.markhor.mobile.servers

const val LinkScheme = "markhor"

fun noticeLink(chatId: String, pairingId: String): String = "$LinkScheme://chat/$chatId?p=$pairingId"

/* tagged links open only on a paired server */
fun noticeTarget(link: String, serverFor: (String) -> String?, fallback: String?): ChatRef? {
    val rest = link.removePrefix("$LinkScheme://chat/").takeIf { it != link } ?: return null
    val id = rest.substringBefore('?')

    if (id.isEmpty() || '/' in id) {
        return null
    }

    val tagged = rest.takeIf { "?p=" in it }?.substringAfter("?p=")?.substringBefore('&')
    val server = if (tagged == null) fallback else serverFor(tagged)

    return server?.let { ChatRef(it, id) }
}

/* one notice per chat per server */
fun noticeTag(chatId: String, pairingId: String): String = "$pairingId:$chatId"

fun tagBelongs(tag: String, pairingIds: Set<String>): Boolean = pairingIds.any { tag.startsWith("$it:") }
