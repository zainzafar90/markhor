package local.markhor.mobile.pair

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
import com.google.android.gms.common.ConnectionResult
import com.google.android.gms.common.GoogleApiAvailability
import com.google.mlkit.common.MlKitException
import com.google.mlkit.vision.barcode.common.Barcode
import com.google.mlkit.vision.codescanner.GmsBarcodeScannerOptions
import com.google.mlkit.vision.codescanner.GmsBarcodeScanning
import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText

@Composable
fun PairScreen(model: MarkhorModel, onPaired: () -> Unit) {
    val scope = rememberCoroutineScope()
    val flow = remember(model) { PairFlow(model, scope) }
    val notice by model.notice.collectAsState()
    val context = LocalContext.current
    val colors = Design.colors

    LaunchedEffect(model) {
        model.pendingLink.collect { pending ->
            if (pending != null) {
                model.takeLink()?.let(flow::open)
            }
        }
    }

    Column(
        Modifier.fillMaxSize().imePadding().verticalScroll(rememberScrollState()).padding(horizontal = 24.dp, vertical = 32.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        ZText("Pair this phone", TextKind.Title, colors.text)
        ZText("On your Mac, open Markhor, choose Pair a phone, and paste the link or scan its QR code.", TextKind.Body, colors.muted)

        notice?.let { ZText(it, TextKind.BodyStrong, colors.needsYou) }

        val preview = flow.preview

        if (preview == null) {
            PairEntry(flow, onPaste = { flow.edit(readClipboard(context)) }, onScan = { scanPair(context, flow) })
        } else {
            PairConfirm(preview, flow, onPaired)
        }

        flow.error?.let { ZText(it, TextKind.Meta, colors.failed) }
    }
}

private fun scanPair(context: Context, flow: PairFlow) {
    if (GoogleApiAvailability.getInstance().isGooglePlayServicesAvailable(context) != ConnectionResult.SUCCESS) {
        flow.scannerUnavailable()
        return
    }

    val options = GmsBarcodeScannerOptions.Builder().setBarcodeFormats(Barcode.FORMAT_QR_CODE).build()

    GmsBarcodeScanning.getClient(context, options).startScan()
        .addOnSuccessListener { flow.scanned(it.rawValue) }
        .addOnFailureListener { failure ->
            if (failure is MlKitException && failure.errorCode in listOf(
                    MlKitException.CODE_SCANNER_UNAVAILABLE,
                    MlKitException.CODE_SCANNER_GOOGLE_PLAY_SERVICES_VERSION_TOO_OLD,
                    MlKitException.UNAVAILABLE,
                )
            ) {
                flow.scannerUnavailable()
            }
        }
}

/* the clipboard is read only when Paste is tapped */
private fun readClipboard(context: Context): String {
    val clipboard = context.getSystemService(ClipboardManager::class.java)
    val item = clipboard?.primaryClip?.takeIf { it.itemCount > 0 }?.getItemAt(0)

    return item?.coerceToText(context)?.toString().orEmpty()
}
