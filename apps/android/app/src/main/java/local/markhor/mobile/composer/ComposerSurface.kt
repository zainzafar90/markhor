/* Derived from Zeron (MIT, © 2026 Wing) */
package local.markhor.mobile.composer

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.markhor.mobile.design.Design

/* one surface, two states; the field keeps one call site so focus survives the switch */
@Composable
fun ComposerSurface(
    expanded: Boolean,
    top: @Composable () -> Unit,
    leading: @Composable () -> Unit,
    field: @Composable (Modifier) -> Unit,
    controls: @Composable () -> Unit,
    action: @Composable () -> Unit,
) {
    val colors = Design.colors
    val shape = RoundedCornerShape(Design.radii.composer.dp)

    Column(
        Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 8.dp)
            .background(colors.panel, shape).border(1.dp, colors.strongLine, shape),
    ) {
        top()

        Row(
            Modifier.fillMaxWidth().heightIn(min = 52.dp).padding(start = if (expanded) 16.dp else 4.dp, end = if (expanded) 16.dp else 6.dp, top = if (expanded) 12.dp else 0.dp),
            verticalAlignment = if (expanded) Alignment.Top else Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(4.dp),
        ) {
            if (!expanded) {
                leading()
            }

            field(Modifier.weight(1f).padding(vertical = if (expanded) 0.dp else 14.dp, horizontal = if (expanded) 0.dp else 6.dp))

            if (!expanded) {
                action()
            }
        }

        if (expanded) {
            Row(
                Modifier.fillMaxWidth().padding(start = 4.dp, end = 8.dp, bottom = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(4.dp),
            ) {
                leading()
                controls()
                Spacer(Modifier.weight(1f))
                action()
            }
        }
    }
}
