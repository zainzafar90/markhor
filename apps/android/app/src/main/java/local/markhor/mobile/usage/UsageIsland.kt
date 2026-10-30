package local.markhor.mobile.usage

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.compose.foundation.background
import local.markhor.mobile.core.UsageIsland
import local.markhor.mobile.design.AgentMark
import local.markhor.mobile.design.IslandBlack
import local.markhor.mobile.design.IslandMuted
import local.markhor.mobile.design.IslandText
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText

/* flat black pill in every theme */
@Composable
fun UsageIsland(island: UsageIsland, onClick: () -> Unit, modifier: Modifier = Modifier) {
    val limit = island.primary

    Row(
        modifier = modifier
            .defaultMinSize(minHeight = 36.dp)
            .clip(CircleShape)
            .background(IslandBlack, CircleShape)
            .clickable(role = Role.Button, onClick = onClick)
            .padding(horizontal = 12.dp)
            .semantics { contentDescription = "${limit.label} ${limit.percent}%, resets ${limit.resetText}. Open usage" },
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(7.dp),
    ) {
        AgentMark(limit.agent, size = 14.dp, tint = IslandText)
        ZText("${limit.percent}%", TextKind.MonoMeta, IslandText)
        ZText(limit.resetText, TextKind.MonoMeta, IslandMuted, maxLines = 1)
    }
}
