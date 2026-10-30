package local.markhor.mobile.deck

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import local.markhor.mobile.app.AwayWalk
import local.markhor.mobile.app.CatchUp
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText

/* sits above the open chat while Catch up walks the changed chats */
@Composable
fun CatchUpBar(catchUp: CatchUp) {
    val walk by catchUp.walk.collectAsState()

    walk?.let { CatchUpBarContent(it, onNext = catchUp::next, onDone = catchUp::finish) }
}

@Composable
private fun CatchUpBarContent(walk: AwayWalk, onNext: () -> Unit, onDone: () -> Unit) {
    val colors = Design.colors

    Row(
        Modifier.fillMaxWidth().background(colors.raised).padding(start = 16.dp, end = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        ZText(walk.position, TextKind.Mono, colors.text)
        ZText(walk.current?.let { awayTag(it.reason) }.orEmpty(), TextKind.Meta, colors.muted)
        Spacer(Modifier.weight(1f))
        BarAction("Done", TextKind.Body, onDone)
        BarAction(if (walk.isLast) "Finish" else "Next", TextKind.BodyStrong, onNext)
    }

    Box(Modifier.fillMaxWidth().height(1.dp).background(colors.line))
}

@Composable
private fun BarAction(label: String, kind: TextKind, onClick: () -> Unit) {
    Box(
        Modifier.defaultMinSize(minWidth = 48.dp, minHeight = 48.dp).clickable(role = Role.Button, onClick = onClick).padding(horizontal = 10.dp),
        contentAlignment = Alignment.Center,
    ) {
        ZText(label, kind, Design.colors.text)
    }
}
