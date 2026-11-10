package local.markhor.mobile.app

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.os.Build
import android.provider.Settings
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext

fun diagnosticsText(app: String, core: String, android: String, device: String): String =
    "Markhor $app\nCore $core\nAndroid $android\nDevice $device"

@Composable
fun SettingsSupportRows(app: String, core: String) {
    val context = LocalContext.current
    var copied by remember { mutableStateOf(false) }

    LinkRow("Notification settings") { openNotificationSettings(context) }
    LinkRow(if (copied) "Copied diagnostics" else "Copy diagnostics") {
        copyText(context, diagnosticsText(app, core, Build.VERSION.RELEASE, "${Build.MANUFACTURER} ${Build.MODEL}"))
        copied = true
    }
}

private fun copyText(context: Context, text: String) {
    val clipboard = context.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager

    clipboard.setPrimaryClip(ClipData.newPlainText("Markhor diagnostics", text))
}

private fun openNotificationSettings(context: Context) {
    val intent = Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS)
        .putExtra(Settings.EXTRA_APP_PACKAGE, context.packageName)
        .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)

    context.startActivity(intent)
}
