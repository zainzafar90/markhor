package local.zenro.mobile.deck

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import local.zenro.mobile.design.R4

/* the same id always picks the same project colour */
fun projectColorIndex(projectId: String?): Int {
    if (projectId == null) {
        return 0
    }

    return Math.floorMod(projectId.hashCode(), R4.projectColors.size)
}

@Composable
fun ProjectMark(projectId: String?, modifier: Modifier = Modifier) {
    val rgb = R4.projectColors[projectColorIndex(projectId)]

    Spacer(modifier.size(10.dp).background(Color(rgb or 0xFF000000), RoundedCornerShape(3.dp)))
}
