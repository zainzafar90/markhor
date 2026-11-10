package local.markhor.mobile.speech

fun utteranceId(read: Int, last: Boolean): String = "markhor-$read-" + if (last) "last" else "part"

fun isCurrentRead(utteranceId: String?, read: Int): Boolean = utteranceId?.startsWith("markhor-$read-") == true

fun isLastOfRead(utteranceId: String?, read: Int): Boolean = utteranceId == utteranceId(read, true)
