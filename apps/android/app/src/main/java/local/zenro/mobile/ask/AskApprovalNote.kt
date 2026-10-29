package local.zenro.mobile.ask

import androidx.compose.runtime.Composable
import local.zenro.mobile.core.ApprovalDetail
import local.zenro.mobile.design.Design
import local.zenro.mobile.design.TextKind
import local.zenro.mobile.design.ZText

/* one line saying why Allow is or is not available */
@Composable
fun ApprovalNote(detail: ApprovalDetail, reachedEnd: Boolean, error: String?) {
    val colors = Design.colors
    val blocked = blockedNotice(detail.allowBlocked)

    when {
        error != null -> ZText(error, TextKind.Meta, colors.failed)
        blocked != null -> ZText(blocked, TextKind.Meta, colors.needsYou)
        !detail.canAllow -> ZText("This approval is no longer pending.", TextKind.Meta, colors.needsYou)
        !reachedEnd -> ZText("Scroll to the end of the command to allow it.", TextKind.Meta, colors.muted)
    }
}
