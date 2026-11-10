package local.markhor.mobile.chat

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText
import local.markhor.mobile.usage.UsageLimitRow

val INSPECTOR_WIDTH: Dp = 300.dp

@Composable
fun ChatInspector(model: MarkhorModel, chat: ChatModel) {
    val colors = Design.colors
    val island by model.usage.collectAsState()

    Row(Modifier.width(INSPECTOR_WIDTH + 1.dp).fillMaxHeight()) {
        Box(Modifier.width(1.dp).fillMaxHeight().background(colors.line))

        Column(
            Modifier.weight(1f).fillMaxHeight().background(colors.ground).verticalScroll(rememberScrollState()).padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            ZText(chat.header?.title ?: "Chat", TextKind.BodyStrong, colors.text, maxLines = 2)

            inspectorRows(chat.header, chat.settings).forEach { (label, value) ->
                Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                    ZText(label, TextKind.Meta, colors.muted, Modifier.weight(1f))
                    ZText(value, TextKind.Body, colors.text, maxLines = 1)
                }
            }

            island?.let {
                ZText("Usage", TextKind.MetaStrong, colors.muted)
                UsageLimitRow(it.primary)
            }
        }
    }
}
