package local.markhor.mobile.newchat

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
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.app.userText
import local.markhor.mobile.core.CoreException
import local.markhor.mobile.design.ButtonKind
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Haptic
import local.markhor.mobile.design.LocalHaptics
import local.markhor.mobile.design.SheetHeader
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZButton
import local.markhor.mobile.design.ZSheet
import local.markhor.mobile.design.ZText

@Composable
fun NewChatSheet(model: MarkhorModel, onClose: () -> Unit, onCreated: (String) -> Unit, fixture: String? = null) {
    val starter = model.newChatStarter
    val phase by starter.phase.collectAsState()
    val haptics = LocalHaptics.current
    val state = remember { NewChatState().also { it.starting = starter.phase.value is StartPhase.Running } }

    LaunchedEffect(Unit) {
        resumeStart(starter, model.resumedNewChat()) { model.awaitNewChat(it) }

        val resumed = starter.phase.value.input
        val projects = model.projects()
        val agents = model.agents()

        if (projects.isFailure || agents.isFailure) {
            state.failed((projects.exceptionOrNull() ?: agents.exceptionOrNull())!!)
        } else {
            state.loaded(projects.getOrThrow(), agents.getOrThrow())
            resumed?.let(state::restore)
            state.picking = fixture == "new-chat-picker"

            if (fixture == "new-chat-filled") {
                state.text = "Add a dark mode toggle to the settings screen"
            }
        }
    }

    LaunchedEffect(phase) {
        state.starting = phase is StartPhase.Running

        when (val now = phase) {
            is StartPhase.Created -> { haptics.play(Haptic.Tick); starter.consume(); onCreated(now.chatId) }
            is StartPhase.Failed -> { state.error = (now.error as? CoreException)?.let(::userText) ?: "Something went wrong."; state.restore(now.input); starter.consume() }
            else -> Unit
        }
    }

    fun start() {
        val input = state.input() ?: return

        state.error = null
        starter.begin(input) { model.createChat(it.projectId, it.agent, it.text) }
    }

    val close = { starter.orphan(); onClose() }

    ZSheet(onDismiss = close) {
        SheetHeader("New chat", null, close)

        if (state.picking) {
            NewChatProjectPicker(state)
        } else {
            NewChatForm(state, ::start)
        }
    }
}

@Composable
private fun NewChatForm(state: NewChatState, start: () -> Unit) {
    val colors = Design.colors

    Column(
        Modifier.fillMaxWidth().imePadding().navigationBarsPadding().padding(horizontal = 20.dp, vertical = 8.dp),
        verticalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        when (val load = state.load) {
            NewChatLoad.Loading -> ZText("Loading projects…", TextKind.Body, colors.muted)
            is NewChatLoad.Failed -> ZText(load.message, TextKind.Body, colors.failed)
            NewChatLoad.Ready -> {
                Label("Project")
                NewChatProjectRow(state)

                if (state.agents.size > 1) {
                    Label("Agent")
                    NewChatAgentChips(state)
                }

                Label("First message")
                NewChatField(state)
                state.error?.let { ZText(it, TextKind.Meta, colors.failed) }
                ZButton(if (state.starting) "Starting…" else "Start", ButtonKind.Primary, start, Modifier.fillMaxWidth(), enabled = state.canStart)
            }
        }
    }
}

@Composable
private fun Label(text: String) {
    ZText(text, TextKind.MetaStrong, Design.colors.muted)
}
