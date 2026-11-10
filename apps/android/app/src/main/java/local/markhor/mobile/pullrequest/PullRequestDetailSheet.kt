package local.markhor.mobile.pullrequest

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.PullRequestDetail
import local.markhor.mobile.core.PullRequestRow
import local.markhor.mobile.deck.failureText
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.SheetHeader
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZSheet
import local.markhor.mobile.design.ZText

/* comment and approve here; the browser holds the rest */
@Composable
fun PullRequestDetailSheet(feed: PullRequestFeed, row: PullRequestRow, onOpen: () -> Unit, onClose: () -> Unit) {
    var phase by remember(row.number) { mutableStateOf<PullRequestPhaseOf>(PullRequestPhaseOf.Loading) }
    var reloads by remember(row.number) { mutableStateOf(0) }

    LaunchedEffect(row.number, reloads) {
        phase = feed.detail(row.number).fold(
            onSuccess = { PullRequestPhaseOf.Loaded(it) },
            onFailure = { PullRequestPhaseOf.Failed(failureText(it)) },
        )
    }

    ZSheet(onDismiss = onClose) {
        SheetHeader(row.title, bylineText(row.number, row.author), onClose)
        Column(Modifier.fillMaxWidth().navigationBarsPadding().padding(horizontal = 20.dp, vertical = 8.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
            DetailBody(phase)
            (phase as? PullRequestPhaseOf.Loaded)?.takeIf { canWrite(it.detail.state) }?.let {
                PullRequestActions(feed, row.number, it.detail.headSha) { reloads++ }
            }
            ZText("Open in browser", TextKind.BodyStrong, Design.colors.text, Modifier.fillMaxWidth().clickable(role = Role.Button, onClick = onOpen).padding(vertical = 14.dp))
        }
    }
}

private sealed interface PullRequestPhaseOf {
    data object Loading : PullRequestPhaseOf
    data class Loaded(val detail: PullRequestDetail) : PullRequestPhaseOf
    data class Failed(val message: String) : PullRequestPhaseOf
}

@Composable
private fun DetailBody(phase: PullRequestPhaseOf) {
    val colors = Design.colors

    when (phase) {
        PullRequestPhaseOf.Loading -> ZText("Loading details", TextKind.Body, colors.muted, Modifier.padding(vertical = 14.dp))
        is PullRequestPhaseOf.Failed -> ZText(phase.message, TextKind.Body, colors.failed, Modifier.padding(vertical = 14.dp))
        is PullRequestPhaseOf.Loaded -> factsOf(phase.detail).forEach { (label, value) ->
            Row(Modifier.fillMaxWidth().padding(vertical = 8.dp), horizontalArrangement = Arrangement.SpaceBetween) {
                ZText(label, TextKind.Body, colors.muted)
                ZText(value, TextKind.Body, colors.text)
            }
        }
    }
}
