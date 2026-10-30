package local.zenro.mobile.app

import android.content.Context
import androidx.work.Constraints
import androidx.work.CoroutineWorker
import androidx.work.ExistingPeriodicWorkPolicy
import androidx.work.NetworkType
import androidx.work.PeriodicWorkRequestBuilder
import androidx.work.WorkManager
import androidx.work.WorkerParameters
import java.util.concurrent.TimeUnit
import local.zenro.mobile.core.ChangeScope
import local.zenro.mobile.core.ClientListener
import local.zenro.mobile.core.CoreException
import local.zenro.mobile.core.ZenroClient
import local.zenro.mobile.pair.PairVault

private const val WORK_NAME = "attention-check"

/* S13: Android runs this about every 15 minutes while the app is away */
fun scheduleAttentionChecks(context: Context) {
    val request = PeriodicWorkRequestBuilder<AttentionWorker>(15, TimeUnit.MINUTES)
        .setConstraints(Constraints.Builder().setRequiredNetworkType(NetworkType.CONNECTED).build())
        .build()

    WorkManager.getInstance(context).enqueueUniquePeriodicWork(WORK_NAME, ExistingPeriodicWorkPolicy.KEEP, request)
}

private fun cancelAttentionChecks(context: Context) {
    WorkManager.getInstance(context).cancelUniqueWork(WORK_NAME)
}

private object Quiet : ClientListener {
    override fun onChange(scope: ChangeScope) = Unit
}

/* its own client: no stream, no cache paint, closed when the run ends */
class AttentionWorker(context: Context, params: WorkerParameters) : CoroutineWorker(context, params) {
    override suspend fun doWork(): Result {
        val client = try {
            ZenroClient(clientConfig(applicationContext), PairVault(applicationContext), Quiet)
        } catch (error: CoreException) {
            logFailure("check start", error)
            return Result.failure()
        }

        return try {
            postAttention(applicationContext, client.backgroundCheck())
            Result.success()
        } catch (error: CoreException.Unpaired) {
            cancelAttentionChecks(applicationContext)
            Result.failure()
        } catch (error: CoreException) {
            logFailure("check", error)
            if (error is CoreException.Offline) Result.retry() else Result.failure()
        } finally {
            client.close()
        }
    }
}
