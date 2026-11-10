package local.markhor.mobile.usage

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.UsageIsland
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.SheetHeader
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZSheet
import local.markhor.mobile.design.ZText

@Composable
fun UsageSheet(island: UsageIsland?, onClose: () -> Unit) {
    ZSheet(onClose) {
        SheetHeader("Usage", "5-hour and weekly limits", onClose)

        Column(
            Modifier.padding(horizontal = 20.dp).padding(bottom = 24.dp).navigationBarsPadding(),
            verticalArrangement = Arrangement.spacedBy(18.dp),
        ) {
            if (island == null) {
                ZText("No agent has reported usage yet.", TextKind.Body, Design.colors.muted)
            } else {
                val limits = listOf(island.primary) + island.others

                if (limits.size > 1) UsageChart(limits)

                limits.forEach { UsageLimitRow(it) }
            }
        }
    }
}
