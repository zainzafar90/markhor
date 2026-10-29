package local.zenro.mobile.newchat

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch
import local.zenro.mobile.app.ZenroModel
import local.zenro.mobile.app.userText
import local.zenro.mobile.core.CoreException
import local.zenro.mobile.design.ButtonKind
import local.zenro.mobile.design.Design
import local.zenro.mobile.design.Haptic
import local.zenro.mobile.design.LocalHaptics
import local.zenro.mobile.design.SheetHeader
import local.zenro.mobile.design.TextKind
import local.zenro.mobile.design.ZButton
import local.zenro.mobile.design.ZSheet
import local.zenro.mobile.design.ZText

@Composable
fun NewChatSheet(model: ZenroModel, onClose: () -> Unit, onCreated: (String) -> Unit, fixture: String? = null) {
    val state = remember { NewChatState() }
    val scope = rememberCoroutineScope()
    val haptics = LocalHaptics.current

    LaunchedEffect(Unit) {
        val projects = model.projects()
        val agents = model.agents()

        if (projects.isFailure || agents.isFailure) {
            state.failed((projects.exceptionOrNull() ?: agents.exceptionOrNull())!!)
        } else {
            state.loaded(projects.getOrThrow(), agents.getOrThrow())
            state.picking = fixture == "new-chat-picker"

            if (fixture == "new-chat-filled") {
                state.text = "Add a dark mode toggle to the settings screen"
            }
        }
    }

    fun start() {
        val agent = state.agent ?: return

        state.starting = true
        state.error = null
        scope.launch {
            model.createChat(state.projectId, agent, state.text)
                .onSuccess { haptics.play(Haptic.Tick); onCreated(it) }
                .onFailure { state.error = (it as? CoreException)?.let(::userText) ?: "Something went wrong." }
            state.starting = false
        }
    }

    ZSheet(onDismiss = onClose) {
        SheetHeader("New chat", null, onClose)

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
