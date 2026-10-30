package local.markhor.mobile.newchat

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.app.userText
import local.markhor.mobile.core.AgentKind
import local.markhor.mobile.core.AgentOption
import local.markhor.mobile.core.CoreException
import local.markhor.mobile.core.ProjectOption
import local.markhor.mobile.core.ResumedNewChat

suspend fun MarkhorModel.projects(): Result<List<ProjectOption>> = call("projects") { it.projects() }

suspend fun MarkhorModel.agents(): Result<List<AgentOption>> = call("agents") { it.agents() }

suspend fun MarkhorModel.createChat(projectId: String?, agent: AgentKind, text: String): Result<String> =
    call("create chat") { it.createChat(projectId, agent, text, emptyList()) }

suspend fun MarkhorModel.resumedNewChat(): ResumedNewChat? = call("resumed new chat") { it.resumedNewChat() }.getOrNull()

suspend fun MarkhorModel.awaitNewChat(chatId: String): Result<String> =
    call("await new chat") { it.awaitNewChat(chatId) }

sealed interface NewChatLoad {
    data object Loading : NewChatLoad
    data object Ready : NewChatLoad
    data class Failed(val message: String) : NewChatLoad
}

/* what the sheet shows; the model's calls stay in the functions above */
class NewChatState {
    var load by mutableStateOf<NewChatLoad>(NewChatLoad.Loading)
    var projects by mutableStateOf<List<ProjectOption>>(emptyList())
    var agents by mutableStateOf<List<AgentOption>>(emptyList())
    var projectId by mutableStateOf<String?>(null)
    var agent by mutableStateOf<AgentKind?>(null)
    var text by mutableStateOf("")
    var error by mutableStateOf<String?>(null)
    var starting by mutableStateOf(false)
    var picking by mutableStateOf(false)

    fun restore(input: StartInput) {
        projectId = input.projectId
        agent = input.agent
        text = input.text
    }

    val project: ProjectOption? get() = projects.firstOrNull { it.id == projectId }

    val canStart: Boolean get() = load is NewChatLoad.Ready && !starting && agent != null && text.isNotBlank()

    fun input(): StartInput? = agent?.let { StartInput(projectId, it, text) }

    fun loaded(found: List<ProjectOption>, offered: List<AgentOption>) {
        projects = found
        agents = offered
        agent = offered.firstOrNull { it.isDefault }?.agent
        projectId = found.firstOrNull()?.id
        load = if (offered.isEmpty()) NewChatLoad.Failed("The server has not said which agents it offers yet.") else NewChatLoad.Ready
        followProjectDefault()
    }

    fun choose(id: String?) {
        projectId = id
        followProjectDefault()
        picking = false
    }

    fun failed(error: Throwable) {
        load = NewChatLoad.Failed((error as? CoreException)?.let(::userText) ?: "Something went wrong.")
    }

    private fun followProjectDefault() {
        val wanted = project?.defaultAgent ?: return

        if (agents.any { it.agent == wanted }) {
            agent = wanted
        }
    }
}
