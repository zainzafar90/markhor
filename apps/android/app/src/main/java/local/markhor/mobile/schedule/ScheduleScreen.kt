package local.markhor.mobile.schedule

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.pulltorefresh.PullToRefreshBox
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.unit.dp
import java.time.ZoneId
import kotlinx.coroutines.launch
import local.markhor.mobile.app.SwitchTrack
import local.markhor.mobile.core.ScheduleRow
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.IconTap
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText

/* pull down to refresh */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun ScheduleScreen(feed: ScheduleFeed, onBack: () -> Unit) {
    val scope = rememberCoroutineScope()

    LaunchedEffect(feed) { feed.load() }

    Column(Modifier.fillMaxWidth().navigationBarsPadding().padding(horizontal = 20.dp, vertical = 8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            IconTap(Icon.ChevronLeft, "Back", onBack)
            ZText("Schedules", TextKind.Title, Design.colors.text, maxLines = 1)
        }

        PullToRefreshBox(isRefreshing = feed.refreshing, onRefresh = { scope.launch { feed.load() } }, modifier = Modifier.fillMaxWidth()) {
            LazyColumn(Modifier.fillMaxWidth().defaultMinSize(minHeight = 240.dp)) { scheduleBody(feed.phase, feed.notice, feed.switching) { row, on -> scope.launch { feed.setEnabled(row, on) } } }
        }
    }
}

private fun LazyListScope.scheduleBody(phase: SchedulePhase, notice: String?, switching: Boolean, onSwitch: (ScheduleRow, Boolean) -> Unit) {
    when (phase) {
        SchedulePhase.Loading -> item { Note("Loading schedules", Design.colors.muted) }
        is SchedulePhase.Failed -> item { Note(phase.message, Design.colors.failed) }
        is SchedulePhase.Loaded -> {
            if (phase.rows.isEmpty()) {
                item { Note("No schedules on this server.", Design.colors.muted) }
                return
            }

            notice?.let { item { Note(it, Design.colors.failed) } }

            items(phase.rows, key = { it.taskId }) { row ->
                ScheduleRowView(row, switching) { onSwitch(row, it) }
                Spacer(Modifier.fillMaxWidth().height(1.dp).background(Design.colors.line))
            }
        }
    }
}

@Composable
private fun Note(text: String, color: Color) {
    ZText(text, TextKind.Body, color, Modifier.padding(vertical = 14.dp))
}

@Composable
private fun ScheduleRowView(row: ScheduleRow, switching: Boolean, onSwitch: (Boolean) -> Unit) {
    val colors = Design.colors

    Column(Modifier.fillMaxWidth().padding(vertical = 12.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            ZText(row.name, TextKind.BodyStrong, colors.text, Modifier.weight(1f), maxLines = 1)
            Box(
                Modifier
                    .defaultMinSize(minWidth = 48.dp, minHeight = 48.dp)
                    .clickable(enabled = !switching, role = Role.Switch) { onSwitch(!row.enabled) }
                    .semantics { contentDescription = "${row.name} schedule"; stateDescription = if (row.enabled) "On" else "Off" },
                contentAlignment = Alignment.Center,
            ) { SwitchTrack(row.enabled) }
        }
        ZText(nextRunText(row, ZoneId.systemDefault(), LocalConfiguration.current.locales[0]), TextKind.Meta, colors.muted, maxLines = 1)
        ZText(lastRunText(row), TextKind.Meta, colors.muted, maxLines = 2)
    }
}
