package local.markhor.mobile.app

import android.content.Context
import androidx.work.Constraints
import androidx.work.CoroutineWorker
import androidx.work.ExistingPeriodicWorkPolicy
import androidx.work.ListenableWorker
import androidx.work.NetworkType
import androidx.work.PeriodicWorkRequest
import androidx.work.PeriodicWorkRequestBuilder
import androidx.work.WorkManager
import androidx.work.WorkerParameters
import java.util.concurrent.TimeUnit
import local.markhor.mobile.core.AttentionAlert
import local.markhor.mobile.core.ChangeScope
import local.markhor.mobile.core.ClientListener
import local.markhor.mobile.core.CoreException
import local.markhor.mobile.core.MarkhorClient
import local.markhor.mobile.pair.PairVault

private const val WORK_NAME = "attention-check"

const val CHECK_EVERY_MINUTES = 15L

/* a check only while backgrounded and paired */
fun shouldScheduleChecks(paired: Boolean, demo: Boolean): Boolean = paired && !demo

/* the first run waits one period instead of firing at once */
fun attentionRequest(): PeriodicWorkRequest =
    PeriodicWorkRequestBuilder<AttentionWorker>(CHECK_EVERY_MINUTES, TimeUnit.MINUTES)
        .setInitialDelay(CHECK_EVERY_MINUTES, TimeUnit.MINUTES)
        .setConstraints(Constraints.Builder().setRequiredNetworkType(NetworkType.CONNECTED).build())
        .build()

/* S13: Android runs this about every 15 minutes while the app is away */
fun scheduleAttentionChecks(context: Context) {
    WorkManager.getInstance(context).enqueueUniquePeriodicWork(WORK_NAME, ExistingPeriodicWorkPolicy.KEEP, attentionRequest())
}

/* the foreground owns the connection; an unpaired phone needs no checks */
fun cancelAttentionChecks(context: Context) {
    WorkManager.getInstance(context).cancelUniqueWork(WORK_NAME)
}

private object Quiet : ClientListener {
    override fun onChange(scope: ChangeScope) = Unit
}

/* told only once the platform posted the notice; a moved pairing takes them back */
fun tellAttention(context: Context, client: MarkhorClient, alerts: List<AttentionAlert>) {
    val posted = postAttention(context, alerts)
    val pairing = posted.firstOrNull()?.pairingId ?: return

    if (!client.confirmTold(pairing, posted.map { it.key })) {
        removeAttention(context, posted)
    }
}

/* its own client: no stream, no cache paint, closed when the run ends */
suspend fun runAttentionCheck(context: Context): ListenableWorker.Result {
    val client = try {
        MarkhorClient(clientConfig(context), PairVault(context), Quiet)
    } catch (error: CoreException) {
        logFailure("check start", error)
        return ListenableWorker.Result.failure()
    }

    return try {
        tellAttention(context, client, client.backgroundCheck())
        ListenableWorker.Result.success()
    } catch (error: CoreException.Unpaired) {
        clearAttention(context)
        cancelAttentionChecks(context)
        ListenableWorker.Result.failure()
    } catch (error: CoreException) {
        logFailure("check", error)
        if (error is CoreException.Offline) ListenableWorker.Result.retry() else ListenableWorker.Result.failure()
    } finally {
        client.close()
    }
}

class AttentionWorker(context: Context, params: WorkerParameters) : CoroutineWorker(context, params) {
    override suspend fun doWork(): Result = runAttentionCheck(applicationContext)
}
