package local.zenro.mobile.pair

const val LinkLimit = 2048

/* pasted links wrap and carry spaces; the core gets one clean line */
fun cleanLink(raw: String): String = raw.filterNot { it.isWhitespace() }.take(LinkLimit)
