package local.markhor.mobile.composer

import androidx.compose.ui.text.input.TextFieldValue

/* what was typed after the submitted text stays */
fun unsentAfter(current: String, submitted: String): String =
    if (current.startsWith(submitted)) current.removePrefix(submitted).trimStart('\n') else current

/* a draft that left the submitted text is never trimmed */
class SubmittedSpan(val submitted: String) {
    private var replaced = false

    /* a selection over the sent text means a paste replaced it */
    fun note(old: TextFieldValue, next: TextFieldValue) {
        if (old.text == next.text) {
            return
        }

        val overwritten = !old.selection.collapsed && old.selection.min < submitted.length

        if (overwritten || !next.text.startsWith(submitted)) {
            replaced = true
        }
    }

    fun unsentAfter(current: String): String =
        if (replaced) current else unsentAfter(current, submitted)
}
