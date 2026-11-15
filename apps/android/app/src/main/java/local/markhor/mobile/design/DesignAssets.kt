package local.markhor.mobile.design

import androidx.annotation.DrawableRes
import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ColorFilter
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import local.markhor.mobile.R
import local.markhor.mobile.core.AgentKind

enum class Icon(@DrawableRes val res: Int) {
    Close(R.drawable.icon_x),
    Check(R.drawable.icon_check),
    ChevronRight(R.drawable.icon_chevron_right),
    ChevronLeft(R.drawable.icon_chevron_left),
    ChevronDown(R.drawable.icon_chevron_down),
    Settings(R.drawable.icon_sliders),
    Archive(R.drawable.icon_archive),
    Eye(R.drawable.icon_eye),
    Clipboard(R.drawable.icon_clipboard),
    Alert(R.drawable.icon_alert),
    Refresh(R.drawable.icon_refresh),
    Inbox(R.drawable.icon_inbox),
    Send(R.drawable.icon_arrow_up),
    Down(R.drawable.icon_arrow_down),
    Attach(R.drawable.icon_paperclip),
    Stop(R.drawable.icon_square),
    Shield(R.drawable.icon_shield),
    Help(R.drawable.icon_help),
    Plus(R.drawable.icon_plus),
    Mic(R.drawable.icon_mic),
    Search(R.drawable.icon_search),
    Laptop(R.drawable.icon_laptop),
    Server(R.drawable.icon_server),
    Folder(R.drawable.icon_folder),
    Terminal(R.drawable.icon_terminal),
    Pencil(R.drawable.icon_pencil),
    List(R.drawable.icon_list),
    GitBranch(R.drawable.icon_git_branch),
}

@Composable
fun ZIcon(icon: Icon, tint: Color, modifier: Modifier = Modifier, size: Dp = 20.dp) {
    Image(
        painter = painterResource(icon.res),
        contentDescription = null,
        modifier = modifier.size(size),
        colorFilter = ColorFilter.tint(tint),
    )
}

@DrawableRes
private fun markRes(agent: AgentKind): Int = when (agent) {
    AgentKind.CLAUDE -> R.drawable.mark_claude
    AgentKind.CODEX -> R.drawable.mark_codex
    AgentKind.OPENCODE -> R.drawable.mark_opencode
    AgentKind.PI -> R.drawable.mark_pi
    AgentKind.CURSOR -> R.drawable.mark_cursor
    AgentKind.ACP -> R.drawable.mark_acp
    AgentKind.FAKE -> R.drawable.mark_fake
}

private fun markTint(agent: AgentKind, colors: DesignColors): Color = when (agent) {
    AgentKind.CLAUDE -> Color(0xFFD97757)
    AgentKind.CODEX, AgentKind.PI, AgentKind.CURSOR, AgentKind.OPENCODE -> colors.text
    AgentKind.ACP -> colors.muted
    AgentKind.FAKE -> colors.faint
}

fun agentLabel(agent: AgentKind): String = when (agent) {
    AgentKind.CLAUDE -> "Claude"
    AgentKind.CODEX -> "Codex"
    AgentKind.OPENCODE -> "OpenCode"
    AgentKind.PI -> "Pi"
    AgentKind.CURSOR -> "Cursor"
    AgentKind.ACP -> "ACP agent"
    AgentKind.FAKE -> "Test agent"
}

@Composable
fun AgentMark(agent: AgentKind, modifier: Modifier = Modifier, size: Dp = 16.dp, tint: Color? = null) {
    Image(
        painter = painterResource(markRes(agent)),
        contentDescription = agentLabel(agent),
        modifier = modifier.size(size),
        colorFilter = ColorFilter.tint(tint ?: markTint(agent, Design.colors)),
    )
}
