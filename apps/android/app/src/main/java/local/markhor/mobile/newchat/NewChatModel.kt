package local.markhor.mobile.newchat

import local.markhor.mobile.app.call
import local.markhor.mobile.app.client
import local.markhor.mobile.app.fleetCall
import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.core.AcpAgentOption
import local.markhor.mobile.core.AgentKind
import local.markhor.mobile.core.AgentOption
import local.markhor.mobile.core.BranchList
import local.markhor.mobile.core.FolderPage
import local.markhor.mobile.core.ModelOption
import local.markhor.mobile.core.NewChatChoices
import local.markhor.mobile.core.ProjectOption
import local.markhor.mobile.core.ResumedNewChat
import local.markhor.mobile.core.ServerProjects
import local.markhor.mobile.servers.ServerBinding

suspend fun MarkhorModel.projects(): Result<List<ServerProjects>> = fleetCall("projects") { it.projects() }

data class ServerAgents(val native: List<AgentOption>, val acp: List<AcpAgentOption>) {
    val none: Boolean get() = native.isEmpty() && acp.isEmpty()
}

/* agents belong to the chosen server */
suspend fun MarkhorModel.agents(server: ServerBinding): Result<ServerAgents> = call("agents", server) { ServerAgents(it.agents(), it.acpAgents()) }

suspend fun MarkhorModel.createChat(server: ServerBinding, input: StartInput): Result<String> =
    call("create chat", server) {
        val choices = NewChatChoices(input.model, input.base, server.ticket)

        when (input.acpAgent) {
            null -> it.createChatWith(input.projectId, input.agent, input.text, input.attachments, choices)
            else -> it.createAcpChatWith(input.projectId, input.acpAgent, input.text, input.attachments, choices)
        }
    }

/* shown at once; the fetch replaces it */
suspend fun MarkhorModel.savedModels(server: ServerBinding, agent: AgentKind): Result<List<ModelOption>> =
    call("saved models", server) { it.savedNewChatModels(agent)?.models.orEmpty() }

suspend fun MarkhorModel.chatModels(server: ServerBinding, agent: AgentKind, projectId: String?): Result<List<ModelOption>> =
    call("new chat models", server) { it.newChatModels(agent, projectId).models }

suspend fun MarkhorModel.acpModels(server: ServerBinding, acpAgent: String): Result<List<ModelOption>> =
    call("acp models", server) { it.newChatAcpModels(acpAgent).models }

/* null: no repo, or the server cannot list */
suspend fun MarkhorModel.chatBranches(server: ServerBinding, projectId: String): Result<BranchList?> =
    call("new chat branches", server) { it.newChatBranches(projectId) }

suspend fun MarkhorModel.awaitNewChat(server: ServerBinding, chatId: String): Result<String> =
    call("await new chat", server) { it.awaitNewChat(chatId) }

suspend fun MarkhorModel.browseFolders(server: ServerBinding, path: String, cursor: String?): Result<FolderPage> =
    call("browse folders", server) { it.browseFolders(path, cursor) }

suspend fun MarkhorModel.openFolder(server: ServerBinding, absolutePath: String): Result<ProjectOption> =
    call("open folder", server) { it.openFolder(absolutePath) }

/* a pending start refills the sheet */
fun MarkhorModel.resumedNewChat(): Pair<String, ResumedNewChat>? =
    serverList.value.firstNotNullOfOrNull { server ->
        client(server.id)?.resumedNewChat()?.let { server.id to it }
    }
