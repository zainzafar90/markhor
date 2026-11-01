package local.markhor.mobile.pair

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText

@Composable
fun PairScreen(model: MarkhorModel, onPaired: () -> Unit) {
    val scope = rememberCoroutineScope()
    val flow = remember(model) { PairFlow(model, scope) }
    val notice by model.notice.collectAsState()
    val colors = Design.colors

    PairLinkIntake(model, flow)

    Column(
        Modifier.fillMaxSize().imePadding().verticalScroll(rememberScrollState()).padding(horizontal = 24.dp, vertical = 32.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        ZText("Pair this phone", TextKind.Title, colors.text)
        ZText("On your Mac, open Markhor, choose Pair a phone, and paste the link or scan its QR code.", TextKind.Body, colors.muted)

        notice?.let { ZText(it, TextKind.BodyStrong, colors.needsYou) }

        PairForm(flow, onPaired)
    }
}
