package local.markhor.mobile.newchat

import local.markhor.mobile.app.bind
import local.markhor.mobile.app.client
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch
import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.app.userText
import local.markhor.mobile.core.CoreException
import local.markhor.mobile.core.ProjectOption
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Haptic
import local.markhor.mobile.design.LocalHaptics
import local.markhor.mobile.design.SheetHeader
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZSheet
import local.markhor.mobile.design.ZText
import local.markhor.mobile.pullrequest.PullRequestFeed
import local.markhor.mobile.pullrequest.PullRequestScreen
import local.markhor.mobile.servers.ChatRef

@Composable
fun NewChatSheet(model: MarkhorModel, onClose: () -> Unit, onCreated: (ChatRef) -> Unit, fixture: String? = null) {
    val starter = model.newChatStarter
    val phase by starter.phase.collectAsState()
    val haptics = LocalHaptics.current
    val scope = rememberCoroutineScope()
    val state = remember { NewChatState().also { it.starting = starter.phase.value is StartPhase.Running } }

    LaunchedEffect(Unit) {
        model.resumedNewChat()?.let { (serverId, saved) ->
            resumeStart(starter, saved, serverId) { model.awaitNewChat(model.bind(serverId), saved.chatId) }
        }

        loadNewChat(model, state, starter.phase.value.input)

        if (state.load is NewChatLoad.Ready) {
            state.page = if (fixture == "new-chat-picker") NewChatPage.Projects else NewChatPage.Form

            if (fixture == "new-chat-filled") {
                state.text = "Add a dark mode toggle to the settings screen"
            }
        }
    }

    LaunchedEffect(phase) {
        state.starting = phase is StartPhase.Running

        when (val now = phase) {
            is StartPhase.Created -> {
                haptics.play(Haptic.Tick)
                starter.consume()

                val note = model.client(now.input.serverId)?.takeBaseNote(now.chatId)

                dropStagedChat(model, state, starter.scope, now.chatId)

                state.created(ChatRef(now.input.serverId, now.chatId), note)?.let(onCreated)
            }
            is StartPhase.Failed -> {
                state.error = (now.error as? CoreException)?.let(::userText) ?: "Something went wrong."
                starter.consume()
                restoreStart(model, state, now.input)
            }
            else -> Unit
        }
    }

    LaunchedEffect(state.server.serverId, state.load) {
        if (state.load is NewChatLoad.Ready) {
            awaitAgents(model, state)
        }
    }

    LaunchedEffect(state.server, state.agent, state.acpAgent, state.projectId, state.load) {
        if (state.load is NewChatLoad.Ready) {
            followModels(model, state)
        }
    }

    LaunchedEffect(state.server, state.projectId, state.load) {
        if (state.load is NewChatLoad.Ready) {
            followBranches(model, state)
        }
    }

    fun start() {
        val input = state.input() ?: return
        val server = state.server

        state.error = null
        starter.begin(input) { model.createChat(server, it) }
    }

    /* picking a project picks its server */
    fun pick(serverId: String, projectId: String?) {
        scope.launch {
            switchServer(model, state, serverId).fold(
                onSuccess = { state.choose(projectId) },
                onFailure = { state.error = (it as? CoreException)?.let(::userText) ?: "Something went wrong."; state.page = NewChatPage.Form },
            )
        }
    }

    fun added(serverId: String, project: ProjectOption) {
        state.withFolder(serverId, project)
        pick(serverId, project.id)
    }

    val context = LocalContext.current
    val requested by model.newChatRequests.pending.collectAsState()

    LaunchedEffect(requested, state.load) {
        if (state.load is NewChatLoad.Ready && requested != null) {
            model.newChatRequests.take()?.let { prefill ->
                if (prefill.prompt.isNotEmpty()) state.text = prefill.prompt

                uploadShared(context, model, state, prefill.files)

                serverOfProject(state.groups, prefill.project)?.let { pick(it, prefill.project) }
            }
        }
    }

    val close = {
        if (phase !is StartPhase.Running) dropStagedChat(model, state, starter.scope, null)

        /* a failed orphaned send archives its staged chat */
        starter.orphan { dropStagedChat(model, state, starter.scope, null) }
        onClose()
    }

    ZSheet(onDismiss = close) {
        SheetHeader("New chat", null, close)

        val note = state.baseNote

        if (note != null) {
            NewChatBaseNote(note.text) { state.openNoted()?.let(onCreated) }
        } else {
            NewChatPages(model, state, ::start, ::pick, ::added)
        }
    }
}

@Composable
private fun NewChatPages(
    model: MarkhorModel,
    state: NewChatState,
    start: () -> Unit,
    pick: (String, String?) -> Unit,
    added: (String, ProjectOption) -> Unit,
) {
    when (val page = state.page) {
        NewChatPage.Form -> NewChatForm(model, state, start)
        NewChatPage.Projects -> NewChatProjectPicker(state, pick, onAddFolder = { state.page = NewChatPage.Folders(it) }, onNewProject = { state.page = NewChatPage.NewProject(it) }, onPullRequests = { server, id, name -> state.page = NewChatPage.PullRequests(server, id, name) })
        is NewChatPage.Folders -> {
            val browser = remember(page.serverId) { FolderBrowser(model, model.bind(page.serverId)) }

            NewChatFolderPicker(browser, onBack = { state.page = NewChatPage.Projects }, onUse = { added(page.serverId, it) })
        }
        is NewChatPage.PullRequests -> {
            val feed = remember(page) { PullRequestFeed(model, model.bind(page.serverId), page.projectId) }

            PullRequestScreen(feed, page.name, onBack = { state.page = NewChatPage.Projects })
        }
        is NewChatPage.NewProject -> {
            val adder = remember(page.serverId) { NewProjectAdder(model, model.bind(page.serverId)) }

            NewChatProjectForm(adder, onBack = { state.page = NewChatPage.Projects }, onDone = { added(page.serverId, it) })
        }
    }
}

@Composable
private fun NewChatForm(model: MarkhorModel, state: NewChatState, start: () -> Unit) {
    val colors = Design.colors
    val uploads = remember(state) { newChatUploadTarget(model, state) }
    val scope = rememberCoroutineScope()

    Column(
        Modifier.fillMaxWidth().imePadding().navigationBarsPadding().padding(horizontal = 12.dp, vertical = 8.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        when (val load = state.load) {
            NewChatLoad.Loading -> ZText("Loading projects…", TextKind.Body, colors.muted)
            is NewChatLoad.Failed -> ZText(load.message, TextKind.Body, colors.failed)
            NewChatLoad.Ready -> {
                state.error?.let { ZText(it, TextKind.Meta, colors.failed, Modifier.padding(horizontal = 6.dp)) }
                NewChatComposer(state, start, uploads) { removeNewChatFile(model, state, scope, it) }
            }
        }
    }
}
