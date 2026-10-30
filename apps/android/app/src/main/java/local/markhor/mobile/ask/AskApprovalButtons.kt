package local.markhor.mobile.ask

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.markhor.mobile.design.ButtonKind
import local.markhor.mobile.design.ZButton

/* Deny is always here; Allow only when the detail says it may be */
@Composable
fun ApprovalButtons(
    allowShown: Boolean,
    allowEnabled: Boolean,
    busy: Boolean,
    failed: Boolean,
    onRetry: () -> Unit,
    onDeny: () -> Unit,
    onAllow: () -> Unit,
) {
    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
        ZButton("Deny", ButtonKind.Secondary, onDeny, Modifier.weight(1f), enabled = !busy)

        if (failed) {
            ZButton("Retry", ButtonKind.Primary, onRetry, Modifier.weight(1f), enabled = !busy)
        } else if (allowShown) {
            ZButton("Allow", ButtonKind.Primary, onAllow, Modifier.weight(1f), enabled = allowEnabled && !busy)
        }
    }
}
