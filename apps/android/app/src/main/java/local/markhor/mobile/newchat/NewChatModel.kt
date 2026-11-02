package local.markhor.mobile.newchat

import local.markhor.mobile.app.call
import local.markhor.mobile.app.client
import local.markhor.mobile.app.fleetCall
import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.core.AgentKind
import local.markhor.mobile.core.AgentOption
import local.markhor.mobile.core.FolderPage
import local.markhor.mobile.core.NewChatChoices
import local.markhor.mobile.core.ProjectOption
import local.markhor.mobile.core.ResumedNewChat
import local.markhor.mobile.core.ServerProjects
import local.markhor.mobile.servers.ServerBinding

suspend fun MarkhorModel.projects(): Result<List<ServerProjects>> = fleetCall("projects") { it.projects() }

/* agents belong to the chosen server */
suspend fun MarkhorModel.agents(server: ServerBinding): Result<List<AgentOption>> = call("agents", server) { it.agents() }

suspend fun MarkhorModel.createChat(server: ServerBinding, projectId: String?, agent: AgentKind, text: String): Result<String> =
    call("create chat", server) {
        it.createChatWith(projectId, agent, text, emptyList(), NewChatChoices(null, null, server.ticket))
    }

suspend fun MarkhorModel.awaitNewChat(server: ServerBinding, chatId: String): Result<String> =
    call("await new chat", server) { it.awaitNewChat(chatId) }

suspend fun MarkhorModel.browseFolders(server: ServerBinding, path: String, cursor: String?): Result<FolderPage> =
    call("browse folders", server) { it.browseFolders(path, cursor) }

suspend fun MarkhorModel.openFolder(server: ServerBinding, absolutePath: String): Result<ProjectOption> =
    call("open folder", server) { it.openFolder(absolutePath) }

/* a start still creating on any server refills the sheet */
fun MarkhorModel.resumedNewChat(): Pair<String, ResumedNewChat>? =
    serverList.value.firstNotNullOfOrNull { server ->
        client(server.id)?.resumedNewChat()?.let { server.id to it }
    }
