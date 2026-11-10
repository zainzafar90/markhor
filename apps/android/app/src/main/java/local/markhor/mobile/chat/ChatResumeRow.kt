package local.markhor.mobile.chat

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.time.format.DateTimeParseException
import java.time.format.FormatStyle
import java.util.Locale
import kotlinx.coroutines.launch
import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.app.bind
import local.markhor.mobile.app.call
import local.markhor.mobile.app.ActionRow
import local.markhor.mobile.app.ToggleRow
import local.markhor.mobile.core.ResumeState
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText
import local.markhor.mobile.servers.ChatRef

/* null: no waiting resume to announce */
fun resumeNote(state: ResumeState?, zone: ZoneId, locale: Locale): String? {
    val at = state?.armed?.resumesAt ?: return null

    return try {
        val time = DateTimeFormatter.ofLocalizedDateTime(FormatStyle.SHORT).withLocale(locale).withZone(zone)

        "Resumes at ${time.format(Instant.parse(at))}"
    } catch (_: DateTimeParseException) {
        "Resume is waiting"
    }
}

suspend fun MarkhorModel.resumeState(ref: ChatRef): Result<ResumeState> =
    bind(ref.serverId).let { server -> call("resume state", server) { it.resumeState(ref.chatId, server.ticket) } }

/* null: nothing waiting to cancel */
fun cancelableTask(state: ResumeState?): String? = state?.armed?.taskId

suspend fun MarkhorModel.cancelResume(taskId: String, ref: ChatRef): Result<Unit> =
    bind(ref.serverId).let { server -> call("cancel resume", server) { it.cancelResume(taskId, server.ticket) } }

suspend fun MarkhorModel.setAutoResume(ref: ChatRef, on: Boolean): Result<Unit> =
    bind(ref.serverId).let { server -> call("auto resume", server) { it.setAutoResume(ref.chatId, on, server.ticket) } }

/* off until loaded, so the row never shifts */
@Composable
fun ChatResumeRow(model: MarkhorModel, ref: ChatRef) {
    val scope = rememberCoroutineScope()
    var state by remember { mutableStateOf<ResumeState?>(null) }
    var failure by remember { mutableStateOf<String?>(null) }

    LaunchedEffect(ref) {
        model.resumeState(ref).onSuccess { state = it }.onFailure { failure = failureMessage(it) }
    }

    val note = failure ?: resumeNote(state, ZoneId.systemDefault(), Locale.getDefault()) ?: "Sends Continue once a usage limit resets."

    Column {
        ToggleRow("Resume at limit reset", state?.autoResume == true) { next ->
            if (state != null) {
                scope.launch {
                    model.setAutoResume(ref, next)
                        .onSuccess { failure = null; model.resumeState(ref).onSuccess { state = it } }
                        .onFailure { failure = failureMessage(it) }
                }
            }
        }

        cancelableTask(state)?.let { task ->
            ActionRow("Cancel waiting resume") {
                scope.launch {
                    model.cancelResume(task, ref)
                        .onSuccess { failure = null; model.resumeState(ref).onSuccess { state = it } }
                        .onFailure { failure = failureMessage(it) }
                }
            }
        }

        ZText(note, TextKind.Meta, if (failure != null) Design.colors.failed else Design.colors.muted, Modifier.padding(horizontal = 14.dp).padding(bottom = 8.dp))
    }
}
