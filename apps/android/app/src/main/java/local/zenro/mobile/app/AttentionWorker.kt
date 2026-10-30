package local.zenro.mobile.app

import android.content.Context
import androidx.work.CoroutineWorker
import androidx.work.WorkerParameters
import local.markhor.mobile.app.runAttentionCheck

/* queued work persists this class name across the rename */
class AttentionWorker(context: Context, params: WorkerParameters) : CoroutineWorker(context, params) {
    override suspend fun doWork(): Result = runAttentionCheck(applicationContext)
}
