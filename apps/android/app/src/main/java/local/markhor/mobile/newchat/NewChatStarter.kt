package local.markhor.mobile.newchat

import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import local.markhor.mobile.core.AgentKind
import local.markhor.mobile.servers.ChatRef

data class StartInput(
    val serverId: String,
    val projectId: String?,
    val agent: AgentKind,
    val text: String,
    val model: String? = null,
    val base: String? = null,
    val acpAgent: String? = null,
    val attachments: List<String> = emptyList(),
)

sealed interface StartPhase {
    data object Idle : StartPhase
    data class Running(val input: StartInput) : StartPhase
    data class Created(val input: StartInput, val chatId: String) : StartPhase
    data class Failed(val input: StartInput, val error: Throwable) : StartPhase
}

val StartPhase.input: StartInput?
    get() = when (this) {
        StartPhase.Idle -> null
        is StartPhase.Running -> input
        is StartPhase.Created -> input
        is StartPhase.Failed -> input
    }

/* outlives the sheet; rotation cannot double-start */
class NewChatStarter(val scope: CoroutineScope, private val openChat: (ChatRef) -> Unit) {
    private val state = MutableStateFlow<StartPhase>(StartPhase.Idle)
    private var orphaned = false
    private var afterOrphanFailure: () -> Unit = {}

    val phase: StateFlow<StartPhase> = state.asStateFlow()

    fun begin(input: StartInput, create: suspend (StartInput) -> Result<String>) {
        if (state.value !is StartPhase.Idle) {
            return
        }

        orphaned = false
        state.value = StartPhase.Running(input)
        scope.launch { finish(input, create(input)) }
    }

    /* user closed sheet: created chat opens itself */
    fun orphan(onFailure: () -> Unit = {}) {
        when (state.value) {
            is StartPhase.Running -> {
                orphaned = true
                afterOrphanFailure = onFailure
            }
            is StartPhase.Created, is StartPhase.Failed -> state.value = StartPhase.Idle
            StartPhase.Idle -> Unit
        }
    }

    /* the sheet showed the outcome */
    fun consume() {
        if (state.value !is StartPhase.Running) {
            state.value = StartPhase.Idle
        }
    }

    private fun finish(input: StartInput, result: Result<String>) {
        val chatId = result.getOrNull()

        if (orphaned) {
            state.value = StartPhase.Idle
            chatId?.let { openChat(ChatRef(input.serverId, it)) } ?: afterOrphanFailure()
        } else {
            state.value = chatId?.let { StartPhase.Created(input, it) }
                ?: StartPhase.Failed(input, result.exceptionOrNull() ?: IllegalStateException("start failed"))
        }
    }
}
