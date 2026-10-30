package local.markhor.mobile.chat

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.snap
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.FadeMillis
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZIcon
import local.markhor.mobile.design.ZText
import local.markhor.mobile.design.reduceMotion

/* shown while scrolled up and rows arrive below */
@Composable
fun ChatNewPill(visible: Boolean, onClick: () -> Unit, modifier: Modifier = Modifier) {
    val colors = Design.colors
    val still = reduceMotion()

    AnimatedVisibility(
        visible,
        modifier,
        enter = fadeIn(if (still) snap() else tween(FadeMillis)),
        exit = fadeOut(if (still) snap() else tween(FadeMillis)),
    ) {
        Row(
            Modifier.clip(CircleShape).background(colors.raised, CircleShape).border(1.dp, colors.strongLine, CircleShape)
                .clickable(role = Role.Button, onClick = onClick).padding(horizontal = 14.dp, vertical = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            ZIcon(Icon.Down, colors.text, size = 16.dp)
            ZText(" new", TextKind.MetaStrong, colors.text)
        }
    }
}
