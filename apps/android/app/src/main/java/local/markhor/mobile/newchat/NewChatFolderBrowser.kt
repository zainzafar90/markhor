package local.markhor.mobile.newchat

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.core.FolderPage
import local.markhor.mobile.core.ProjectOption
import local.markhor.mobile.deck.failureText
import local.markhor.mobile.servers.ServerBinding

/* browses one server only; stale replies are dropped */
class FolderBrowser(private val model: MarkhorModel, private val server: ServerBinding) {
    var page by mutableStateOf<FolderPage?>(null)
        private set
    var loading by mutableStateOf(false)
        private set
    var opening by mutableStateOf(false)
        private set
    var error by mutableStateOf<String?>(null)
        private set

    private var navigation = 0

    suspend fun load(path: String = "") {
        navigation += 1

        val mine = navigation

        loading = true
        error = null
        model.browseFolders(server, path, null).fold(
            onSuccess = { if (mine == navigation) page = it },
            onFailure = { if (mine == navigation) error = failureText(it) },
        )

        if (mine == navigation) {
            loading = false
        }
    }

    /* a late open must not change the choice */
    fun leave() {
        navigation += 1
        loading = false
    }

    suspend fun enter(name: String) = load(childPath(page?.path.orEmpty(), name))

    suspend fun goUp() = load(parentPath(page?.path.orEmpty()))

    suspend fun loadMore() {
        val current = page ?: return
        val cursor = current.nextCursor ?: return

        if (loading) {
            return
        }

        val mine = navigation

        loading = true
        model.browseFolders(server, current.path, cursor).fold(
            onSuccess = { next -> if (mine == navigation) page = next.copy(entries = current.entries + next.entries) },
            onFailure = { if (mine == navigation) error = failureText(it) },
        )

        if (mine == navigation) {
            loading = false
        }
    }

    suspend fun open(): ProjectOption? {
        val path = page?.absolutePath ?: return null

        if (opening) {
            return null
        }

        val mine = navigation

        opening = true
        error = null

        val result = model.openFolder(server, path)

        opening = false

        return result.fold(
            onSuccess = { if (mine == navigation) it else null },
            onFailure = { error = failureText(it); null },
        )
    }
}
