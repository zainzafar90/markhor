package local.markhor.mobile.composer

data class DictationMerged(val text: String, val caret: Int)

fun mergeDictation(prefix: String, suffix: String, transcript: String): DictationMerged {
    val spoken = transcript.trim()

    if (spoken.isEmpty()) {
        return DictationMerged(prefix + suffix, prefix.length)
    }

    val head = prefix + (if (prefix.isNotEmpty() && !prefix.last().isWhitespace()) " " else "") + spoken
    val tail = if (suffix.isNotEmpty() && !suffix.first().isWhitespace()) " $suffix" else suffix

    return DictationMerged(head + tail, head.length)
}
