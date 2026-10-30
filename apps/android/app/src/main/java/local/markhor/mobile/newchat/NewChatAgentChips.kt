package local.markhor.mobile.newchat

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import local.markhor.mobile.design.AgentMark
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText
import local.markhor.mobile.design.agentLabel
import local.markhor.mobile.design.flatPanel

@Composable
fun NewChatAgentChips(state: NewChatState) {
    val colors = Design.colors

    Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        state.agents.forEach { option ->
            val on = state.agent == option.agent

            Row(
                Modifier
                    .defaultMinSize(minHeight = 44.dp)
                    .flatPanel(if (on) colors.raised else colors.panel, if (on) colors.strongLine else colors.line, Design.radii.button.dp)
                    .clip(RoundedCornerShape(Design.radii.button.dp))
                    .clickable(role = Role.RadioButton) { state.agent = option.agent }
                    .padding(horizontal = 12.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                AgentMark(option.agent)
                ZText(agentLabel(option.agent), TextKind.BodyStrong, if (on) colors.text else colors.muted, maxLines = 1)
            }
        }
    }
}
