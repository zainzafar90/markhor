package local.markhor.mobile.app

import android.util.Log
import local.markhor.mobile.core.CoreException

private const val TAG = "MarkhorCore"

fun userText(error: CoreException): String = when (error) {
    is CoreException.Invalid -> error.reason
    is CoreException.Unpaired -> "This phone was unpaired."
    is CoreException.Offline -> "No reply from this server. It may have gone through; check before trying again."
    is CoreException.Rejected -> error.detail
    is CoreException.Storage -> if (error.transient) "Secure storage is busy. Try again." else "Secure storage could not be read."
    is CoreException.NotPending -> "That was already handled."
    is CoreException.RunChanged -> "The run changed. Check the chat and try again."
    is CoreException.Cancelled -> ""
    is CoreException.Internal -> "Something went wrong in the app core."
}

/* codes and statuses only, never message text */
fun logFailure(step: String, error: CoreException) {
    val detail = when (error) {
        is CoreException.Rejected -> "rejected ${error.status} ${error.code}"
        else -> error.javaClass.simpleName
    }

    Log.w(TAG, "$step failed: $detail")
}
