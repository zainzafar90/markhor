package local.markhor.mobile.pair

import android.content.ClipboardManager
import android.content.Context
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.platform.LocalContext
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

/* a link that arrived mid-claim waits for it to end */
@Composable
fun PairLinkIntake(model: MarkhorModel, flow: PairFlow) {
    val link by model.pendingLink.collectAsState()
    val claiming by model.claiming.collectAsState()

    LaunchedEffect(link, claiming) {
        if (link != null && !claiming) {
            model.takeLink()?.let(flow::open)
        }
    }
}

@Composable
fun PairForm(flow: PairFlow, onPaired: () -> Unit) {
    val context = LocalContext.current
    val preview = flow.preview

    if (preview == null) {
        PairEntry(flow, onPaste = { flow.edit(readClipboard(context)) }, onScan = { scanPair(context, flow) })
    } else {
        PairConfirm(preview, flow, onPaired)
    }

    flow.error?.let { ZText(it, TextKind.Meta, Design.colors.failed) }
}

internal fun scanPair(context: Context, flow: PairFlow) {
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

/* clipboard read only on Paste tap */
internal fun readClipboard(context: Context): String {
    val clipboard = context.getSystemService(ClipboardManager::class.java)
    val item = clipboard?.primaryClip?.takeIf { it.itemCount > 0 }?.getItemAt(0)

    return item?.coerceToText(context)?.toString().orEmpty()
}
