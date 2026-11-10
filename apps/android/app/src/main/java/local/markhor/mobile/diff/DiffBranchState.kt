package local.markhor.mobile.diff

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch
import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.chat.failureMessage
import local.markhor.mobile.servers.ChatRef

class DiffBranchState(
    private val model: MarkhorModel,
    private val ref: ChatRef,
    private val scope: CoroutineScope,
    private val idle: () -> Boolean,
    private val lock: (Boolean) -> Unit,
    private val onChanged: suspend () -> Unit,
) {
    var open by mutableStateOf(false)
        private set
    var busy by mutableStateOf(false)
        private set
    var names by mutableStateOf<List<String>>(emptyList())
        private set
    var current by mutableStateOf<String?>(null)
        private set
    var notice by mutableStateOf<String?>(null)
        private set
    var problem by mutableStateOf<String?>(null)
        private set
    var newName by mutableStateOf("")
    var search by mutableStateOf("")
    var capped by mutableStateOf(false)
        private set

    fun toggle() {
        if (busy) {
            return
        }

        open = !open
        problem = null
        if (open) {
            search = ""
            scope.launch { fetch(null) }
        }
    }

    fun submitSearch() {
        if (!busy) {
            scope.launch { fetch(branchQuery(search)) }
        }
    }

    fun run(step: BranchStep) {
        if (busy) {
            return
        }

        if (!idle()) {
            problem = "Finish the commit or push first."
            return
        }

        scope.launch {
            busy = true
            lock(true)
            notice = null
            problem = null
            model.sendBranch(ref, step).onSuccess {
                notice = branchNotice(it, step)
                open = false
                newName = ""
                current = null
                onChanged()
            }.onFailure { problem = failureMessage(it) }
            lock(false)
            busy = false
        }
    }

    fun invalidate() {
        current = null
    }

    private suspend fun fetch(query: String?) {
        busy = true
        problem = null
        model.loadBranches(ref, query).onSuccess {
            names = it.branches
            current = it.current
            if (query == null) capped = it.truncated
        }.onFailure { problem = failureMessage(it) }
        busy = false
    }
}
