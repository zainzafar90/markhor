package local.markhor.mobile.diff

import java.util.Locale
import local.markhor.mobile.core.DiffFileState
import local.markhor.mobile.core.DiffPatchView
import local.markhor.mobile.core.DiffView

fun fileName(path: String): String = path.substringAfterLast('/')

fun folderOf(path: String): String? = path.substringBeforeLast('/', "").ifEmpty { null }

fun sizeText(bytes: ULong): String {
    val value = bytes.toDouble()

    return when {
        value < 1024 -> "$bytes B"
        value < 1024 * 1024 -> String.format(Locale.US, "%.0f KB", value / 1024)
        else -> String.format(Locale.US, "%.1f MB", value / (1024 * 1024))
    }
}

/* null when the patch is plain text to draw */
fun patchNote(patch: DiffPatchView): String? = when (patch) {
    is DiffPatchView.Text -> if (patch.lines.isEmpty()) "No textual changes." else null
    DiffPatchView.Binary -> "Binary file. No preview."
    is DiffPatchView.TooLarge -> "Too large to show here (${sizeText(patch.bytes)}). Open it on your computer."
}

fun diffSummary(view: DiffView): String {
    val count = view.files.size
    val files = if (count == 1) "1 file" else "$count files"
    val base = "$files changed against ${view.baseBranch}"

    return if (view.truncated) "$base. Showing the first part." else base
}

fun stateWord(state: DiffFileState): String = when (state) {
    DiffFileState.ADDED -> "Added"
    DiffFileState.MODIFIED -> "Modified"
    DiffFileState.DELETED -> "Deleted"
    DiffFileState.RENAMED -> "Renamed"
}

fun tabsToSpaces(text: String): String = text.replace("\t", "    ")
