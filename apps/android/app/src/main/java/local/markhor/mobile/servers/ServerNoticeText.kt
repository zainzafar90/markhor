package local.markhor.mobile.servers

fun unpairedNotice(name: String): String = "$name unpaired this phone."

fun movedNotice(name: String, host: String): String = "$name now uses $host."

fun offlineServersText(names: List<String>): String? = when (names.size) {
    0 -> null
    1 -> "${names[0]} is offline. Its chats may be out of date."
    else -> "${names.size} servers are offline."
}

/* server name shows only when the card carries it */
fun projectLine(project: String?, server: String?): String =
    listOfNotNull(project ?: "No project", server).joinToString(" · ")
