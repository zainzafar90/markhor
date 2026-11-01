package local.markhor.mobile.pair

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.design.SheetHeader
import local.markhor.mobile.design.ZSheet

/* a link or scan never claims alone */
@Composable
fun AddServerSheet(model: MarkhorModel, onClose: () -> Unit) {
    val scope = rememberCoroutineScope()
    val flow = remember(model) { PairFlow(model, scope) }

    PairLinkIntake(model, flow)

    ZSheet(onClose) {
        SheetHeader("Add server", null, onClose)

        Column(
            Modifier.imePadding().navigationBarsPadding().verticalScroll(rememberScrollState()).padding(horizontal = 20.dp, vertical = 8.dp),
            verticalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            PairForm(flow, onPaired = onClose)
        }
    }
}
