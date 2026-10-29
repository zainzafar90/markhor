package local.zenro.mobile.pair

import android.content.ClipboardManager
import android.content.Context
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import local.zenro.mobile.app.ZenroModel
import local.zenro.mobile.design.Design
import local.zenro.mobile.design.TextKind
import local.zenro.mobile.design.ZText

@Composable
fun PairScreen(model: ZenroModel, onPaired: () -> Unit) {
    val scope = rememberCoroutineScope()
    val flow = remember(model) { PairFlow(model, scope) }
    val notice by model.notice.collectAsState()
    val deepLink by model.pendingLink.collectAsState()
    val context = LocalContext.current
    val colors = Design.colors

    LaunchedEffect(deepLink) {
        deepLink?.let {
            flow.edit(it)
            flow.review()
            model.consumeLink()
        }
    }

    Column(
        Modifier.fillMaxSize().imePadding().verticalScroll(rememberScrollState()).padding(horizontal = 24.dp, vertical = 32.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        ZText("Pair this phone", TextKind.Title, colors.text)
        ZText("On your Mac, open Zenro, choose Pair a phone, and copy the link.", TextKind.Body, colors.muted)

        notice?.let { ZText(it, TextKind.BodyStrong, colors.needsYou) }

        val preview = flow.preview

        if (preview == null) {
            PairEntry(flow, onPaste = { flow.edit(readClipboard(context)) })
        } else {
            PairConfirm(preview, flow, onPaired)
        }

        flow.error?.let { ZText(it, TextKind.Meta, colors.failed) }
    }
}

/* the clipboard is read only when Paste is tapped */
private fun readClipboard(context: Context): String {
    val clipboard = context.getSystemService(ClipboardManager::class.java)
    val item = clipboard?.primaryClip?.takeIf { it.itemCount > 0 }?.getItemAt(0)

    return item?.coerceToText(context)?.toString().orEmpty()
}
