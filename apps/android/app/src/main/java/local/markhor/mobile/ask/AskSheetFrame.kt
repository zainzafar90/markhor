package local.markhor.mobile.ask

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText

@Composable
fun AskLoading() {
    ZText("Loading…", TextKind.Body, Design.colors.muted, Modifier.padding(20.dp))
}

@Composable
fun AskFailure(message: String) {
    Column(Modifier.fillMaxWidth().padding(20.dp).navigationBarsPadding()) {
        ZText(message, TextKind.Body, Design.colors.failed)
    }
}

fun contextLine(project: String?, agent: String?): String = listOfNotNull(project, agent).joinToString(" › ")
