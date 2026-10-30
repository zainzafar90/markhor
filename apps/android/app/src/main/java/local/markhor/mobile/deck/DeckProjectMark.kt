package local.markhor.mobile.deck

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import local.markhor.mobile.design.R4
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText

/* the same id always picks the same project colour */
fun projectColorIndex(projectId: String?): Int {
    if (projectId == null) {
        return 0
    }

    return Math.floorMod(projectId.hashCode(), R4.projectColors.size)
}

/* a small rounded square with the project's initial, as the desktop deck draws it */
@Composable
fun ProjectMark(projectId: String?, name: String?, modifier: Modifier = Modifier) {
    val rgb = R4.projectColors[projectColorIndex(projectId)]
    val ground = Color(R4.night.ground or 0xFF000000)

    Box(
        modifier.size(16.dp).background(Color(rgb or 0xFF000000), RoundedCornerShape(4.dp)),
        contentAlignment = Alignment.Center,
    ) {
        ZText(initialOf(name), TextKind.Caption, ground)
    }
}

fun initialOf(name: String?): String = name?.trim()?.firstOrNull()?.uppercase() ?: "\u00B7"
