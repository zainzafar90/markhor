package local.markhor.mobile.chat

import local.markhor.mobile.core.ArtifactEntry
import local.markhor.mobile.core.ChangedEntry
import local.markhor.mobile.core.ChatRow
import local.markhor.mobile.core.FileCardKind
import local.markhor.mobile.core.RowBody

fun chipTitle(count: Int): String = "Artifacts · $count"

fun chipLabel(count: Int): String = "Artifacts, $count ${if (count == 1) "item" else "items"}"

/* the caption, else the folder */
fun artifactDetail(entry: ArtifactEntry): String? = entry.caption ?: entry.folder.ifEmpty { null }

fun artifactKindWord(entry: ArtifactEntry): String = when {
    entry.page -> "page"
    entry.kind == FileCardKind.IMAGE -> "image"
    else -> "file"
}

/* name, kind, caption, then whether it is gone */
fun artifactRowLabel(entry: ArtifactEntry, gone: Boolean): String = listOfNotNull(
    entry.name,
    artifactKindWord(entry),
    if (entry.edited) "edited" else null,
    entry.caption,
    if (gone) "not available" else null,
).joinToString(", ")

fun changedLabel(entry: ChangedEntry): String {
    val counts = entry.additions?.takeIf { !entry.created }?.let { "$it added, ${entry.deletions ?: 0u} removed" }

    return listOfNotNull(entry.name, if (entry.created) "created" else "edited", counts).joinToString(", ")
}

fun moreChangedText(more: UInt): String = "$more more changed ${if (more == 1u) "file" else "files"} in Changes"

fun jumpHint(from: String?): String? = from?.let { "From: $it" }

fun goneByRule(entry: ArtifactEntry): Boolean = entry.kind == FileCardKind.IMAGE && entry.size > MAX_IMAGE_BYTES

/* only these rows reach the core */
fun artifactRows(rows: List<ChatRow>): List<ChatRow> = rows.filter {
    it.body is RowBody.User || it.body is RowBody.FileCard || it.body is RowBody.ToolGroup
}

fun rowMarks(rows: List<ChatRow>): List<String> = rows.map { "${it.key}#${it.revision}" }

fun editCount(rows: List<ChatRow>): Int =
    rows.sumOf { row -> (row.body as? RowBody.ToolGroup)?.tools?.sumOf { it.edits.size } ?: 0 }
