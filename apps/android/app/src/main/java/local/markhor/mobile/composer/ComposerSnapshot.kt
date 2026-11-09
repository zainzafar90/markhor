package local.markhor.mobile.composer

/* what was typed after the submitted text stays */
fun unsentAfter(current: String, submitted: String): String =
    if (current.startsWith(submitted)) current.removePrefix(submitted).trimStart('\n') else current

/* a draft that left the submitted text is never trimmed */
class SubmittedSpan(val submitted: String) {
    private var replaced = false

    fun note(next: String) {
        if (!next.startsWith(submitted)) {
            replaced = true
        }
    }

    fun unsentAfter(current: String): String =
        if (replaced) current else unsentAfter(current, submitted)
}
