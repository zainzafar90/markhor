package local.markhor.mobile.app

import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import local.markhor.mobile.servers.LinkScheme

const val InboxHost = "inbox"

fun isInboxLink(link: String?): Boolean = link == "$LinkScheme://$InboxHost"

/* handed over once, so a rotation never replays it */
class InboxRequests {
    private val state = MutableStateFlow(false)
    val pending: StateFlow<Boolean> = state.asStateFlow()

    fun request() {
        state.value = true
    }

    fun take() {
        state.value = false
    }
}
