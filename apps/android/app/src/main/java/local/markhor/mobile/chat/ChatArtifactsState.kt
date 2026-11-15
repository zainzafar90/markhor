package local.markhor.mobile.chat

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import local.markhor.mobile.core.ArtifactList
import local.markhor.mobile.core.ChangedFile
import local.markhor.mobile.core.ChatRow
import local.markhor.mobile.core.artifactList

private val EMPTY = ArtifactList(emptyList(), emptyList(), 0u, 0u)

/* the list follows the chat while the sheet is open */
class ChatArtifactsState(private val build: (List<ChatRow>, List<ChangedFile>) -> ArtifactList = ::artifactList) {
    var list by mutableStateOf(EMPTY)
        private set

    private var rows: List<ChatRow> = emptyList()
    private var changes: List<ChangedFile> = emptyList()
    private var signature: List<String> = emptyList()
    private var fetchedFor: Int? = null
    private var loading = false

    /* true when an idle chat should read the diff again */
    fun update(all: List<ChatRow>, running: Boolean): Boolean {
        val next = artifactRows(all)
        val marks = rowMarks(next)

        if (marks != signature) {
            signature = marks
            rows = next
            list = build(rows, changes)
        }

        return !running && !loading && fetchedFor != editCount(rows)
    }

    suspend fun reload(fetch: suspend () -> Result<List<ChangedFile>>) {
        if (loading) {
            return
        }

        loading = true
        fetchedFor = editCount(rows)

        try {
            fetch().onSuccess {
                changes = it
                list = build(rows, changes)
            }
        } finally {
            loading = false
        }
    }
}
