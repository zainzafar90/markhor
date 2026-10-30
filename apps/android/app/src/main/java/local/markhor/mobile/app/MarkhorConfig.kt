package local.markhor.mobile.app

import android.app.Application
import android.content.Context
import local.markhor.mobile.BuildConfig
import local.markhor.mobile.core.ClientConfig

/* the foreground model and the background worker build the same client */
fun clientConfig(context: Context): ClientConfig = ClientConfig(
    userAgent = "Markhor/${versionName(context)} (Android; Mobile)",
    cacheDir = context.noBackupFilesDir.path,
    allowLoopbackHttp = BuildConfig.DEBUG,
)

private fun versionName(context: Context): String =
    context.packageManager.getPackageInfo(context.packageName, 0).versionName ?: "0"
