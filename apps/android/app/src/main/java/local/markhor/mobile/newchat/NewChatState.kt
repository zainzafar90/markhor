package local.markhor.mobile.newchat

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import local.markhor.mobile.app.userText
import local.markhor.mobile.core.AcpAgentOption
import local.markhor.mobile.core.AgentKind
import local.markhor.mobile.core.AgentOption
import local.markhor.mobile.core.CoreException
import local.markhor.mobile.core.ProjectOption
import local.markhor.mobile.core.ServerProjects
import local.markhor.mobile.design.agentLabel
import local.markhor.mobile.servers.ChatRef
import local.markhor.mobile.servers.ServerBinding
import local.markhor.mobile.servers.chipTitle
import local.markhor.mobile.servers.withProject

sealed interface NewChatLoad {
    data object Loading : NewChatLoad
    data object Ready : NewChatLoad
    data class Failed(val message: String) : NewChatLoad
}

sealed interface NewChatPage {
    data object Form : NewChatPage
    data object Projects : NewChatPage
    data class Folders(val serverId: String) : NewChatPage
    data class NewProject(val serverId: String) : NewChatPage
    data class PullRequests(val serverId: String, val projectId: String, val name: String) : NewChatPage
}

data class BaseNote(val text: String, val chat: ChatRef)

class NewChatState {
    var load by mutableStateOf<NewChatLoad>(NewChatLoad.Loading)
    var groups by mutableStateOf<List<ServerProjects>>(emptyList())
    var server by mutableStateOf(ServerBinding("", null))
    var agents by mutableStateOf<List<AgentOption>>(emptyList())
    var acpAgents by mutableStateOf<List<AcpAgentOption>>(emptyList())
    var projectId by mutableStateOf<String?>(null)
    var agent by mutableStateOf<AgentKind?>(null)
        private set

    /* set only while the agent is ACP */
    var acpAgent by mutableStateOf<String?>(null)
        private set
    var text by mutableStateOf("")
    var error by mutableStateOf<String?>(null)
    var starting by mutableStateOf(false)
    var page by mutableStateOf<NewChatPage>(NewChatPage.Form)
    var lostServer by mutableStateOf<String?>(null)
    var baseNote by mutableStateOf<BaseNote?>(null)
    val picks = NewChatPicks()
    val files = NewChatFiles()

    val several: Boolean get() = groups.size > 1

    private val group: ServerProjects? get() = groups.firstOrNull { it.serverId == server.serverId }

    val project: ProjectOption? get() = group?.projects?.firstOrNull { it.id == projectId }

    val chip: String get() = chipTitle(project?.name, group?.name, several)

    val canStart: Boolean get() = load is NewChatLoad.Ready && !starting && agent != null && (agent != AgentKind.ACP || acpAgent != null) && (text.isNotBlank() || files.readyIds.isNotEmpty()) && !files.uploading && lostServer == null

    val modelsScope: List<Any?> get() = listOf(server.serverId, agent, acpAgent, projectId)

    val branchesScope: List<Any?> get() = listOf(server.serverId, projectId)

    val agentChoices: Int get() = agents.size + acpAgents.size

    val agentTitle: String
        get() = acpAgents.firstOrNull { it.id == acpAgent }?.label ?: agent?.let(::agentLabel).orEmpty()

    fun pickAgent(kind: AgentKind) {
        agent = kind
        acpAgent = null
    }

    fun pickAcp(id: String) {
        agent = AgentKind.ACP
        acpAgent = id
    }

    fun restore(input: StartInput) {
        projectId = input.projectId
        agent = input.agent
        acpAgent = input.acpAgent
        text = input.text
        files.restore(input.attachments)
        picks.recover(input.model, input.base, modelsScope, branchesScope)
    }

    /* the draft keeps its server; the person must pick another */
    fun keepDraft(input: StartInput) {
        text = input.text
        lostServer = input.serverId
        projectId = null
        error = "Can't reach that server. Pick a project to send this."
    }

    /* the chat to open now; a fetch note holds it back */
    fun created(chat: ChatRef, note: String?): ChatRef? {
        if (note == null) {
            return chat
        }

        baseNote = BaseNote(note, chat)

        return null
    }

    fun openNoted(): ChatRef? {
        val held = baseNote?.chat

        baseNote = null

        return held
    }

    fun input(): StartInput? = agent?.let { StartInput(server.serverId, projectId, it, text, picks.modelId, picks.branch, acpAgent, files.readyIds) }

    /* the first online server opens the sheet */
    fun loaded(found: List<ServerProjects>, first: ServerBinding, offered: List<AgentOption>, acp: List<AcpAgentOption> = emptyList()) {
        groups = found
        selectServer(first, offered, acp)
        projectId = group?.projects?.firstOrNull()?.id
        load = NewChatLoad.Ready
        followProjectDefault()
    }

    fun selectServer(next: ServerBinding, offered: List<AgentOption>, acp: List<AcpAgentOption> = emptyList()) {
        server = next
        offerAgents(offered, acp)
    }

    /* native default first; an ACP-only server starts on its first */
    fun offerAgents(offered: List<AgentOption>, acp: List<AcpAgentOption> = emptyList()) {
        agents = offered
        acpAgents = acp
        agent = offered.firstOrNull { it.isDefault }?.agent
        acpAgent = null
        acp.firstOrNull()?.takeIf { agent == null }?.let { pickAcp(it.id) }
        followProjectDefault()
    }

    fun choose(id: String?) {
        projectId = id
        lostServer = null
        followProjectDefault()
        page = NewChatPage.Form
    }

    fun withFolder(serverId: String, project: ProjectOption) {
        groups = withProject(groups, serverId, project)
    }

    fun failed(error: Throwable) {
        load = NewChatLoad.Failed((error as? CoreException)?.let(::userText) ?: "Something went wrong.")
    }

    fun failed(message: String) {
        load = NewChatLoad.Failed(message)
    }

    private fun followProjectDefault() {
        val wanted = project?.defaultAgent ?: return

        if (agents.any { it.agent == wanted }) {
            pickAgent(wanted)
        }
    }
}
