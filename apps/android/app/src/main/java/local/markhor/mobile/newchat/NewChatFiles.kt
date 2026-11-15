package local.markhor.mobile.newchat

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.graphics.ImageBitmap
import local.markhor.mobile.composer.Staged
import local.markhor.mobile.composer.nextLocalId
import local.markhor.mobile.servers.ServerBinding

/* a staged chat and the server that holds it */
data class StagedHome(val server: ServerBinding, val chat: String)

/* files added before the first message; they live in the made chat */
class NewChatFiles {
    val staged = mutableStateListOf<Staged>()

    /* set once the form is gone; late uploads are archived */
    var closed = false
        private set

    /* the chat the files were uploaded into */
    var home: StagedHome? = null

    /* a chip removed mid-Start must not return */
    private val removed = mutableSetOf<String>()

    val readyIds: List<String> get() = staged.mapNotNull { it.id }

    val uploading: Boolean get() = staged.any { it.id == null && !it.failed }

    fun stage(item: Staged) {
        staged.add(item)
    }

    /* the problem text, when the upload failed */
    fun finish(localId: Long, result: Result<String>): Throwable? {
        val at = staged.indexOfFirst { it.localId == localId }

        if (at < 0) {
            return null
        }

        result
            .onSuccess { staged[at] = staged[at].copy(id = it) }
            .onFailure { staged[at] = staged[at].copy(failed = true) }

        return result.exceptionOrNull()
    }

    /* the made chat, once; clears chips */
    fun takeHome(): StagedHome? {
        val chat = home

        closed = true
        home = null
        staged.clear()

        return chat
    }

    /* chips return for ids a failed send held; newer ones stay */
    fun restore(ids: List<String>) {
        val skip = readyIds.toSet() + removed

        ids.filter { it !in skip }.forEach { staged.add(Staged(nextLocalId(), "attachment", it)) }
    }

    fun preview(localId: Long, image: ImageBitmap) {
        val at = staged.indexOfFirst { it.localId == localId }

        if (at >= 0) {
            staged[at] = staged[at].copy(preview = image)
        }
    }

    fun remove(item: Staged) {
        staged.remove(item)
        item.id?.let(removed::add)
    }
}
