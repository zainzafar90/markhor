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
import local.markhor.mobile.core.CoreException
import local.markhor.mobile.core.MarkhorFleet

private const val WORK_NAME = "attention-check"

const val CHECK_EVERY_MINUTES = 15L

/* a check only while backgrounded and paired */
fun shouldScheduleChecks(paired: Boolean, demo: Boolean): Boolean = paired && !demo

/* first run waits one period */
fun attentionRequest(): PeriodicWorkRequest =
    PeriodicWorkRequestBuilder<AttentionWorker>(CHECK_EVERY_MINUTES, TimeUnit.MINUTES)
        .setInitialDelay(CHECK_EVERY_MINUTES, TimeUnit.MINUTES)
        .setConstraints(Constraints.Builder().setRequiredNetworkType(NetworkType.CONNECTED).build())
        .build()

/* S13: runs about every 15 minutes away */
fun scheduleAttentionChecks(context: Context) {
    WorkManager.getInstance(context).enqueueUniquePeriodicWork(WORK_NAME, ExistingPeriodicWorkPolicy.KEEP, attentionRequest())
}

/* foreground owns the connection; unpaired needs none */
fun cancelAttentionChecks(context: Context) {
    WorkManager.getInstance(context).cancelUniqueWork(WORK_NAME)
}

/* a server that unpaired meanwhile loses its notices */
suspend fun runAttentionCheck(context: Context): ListenableWorker.Result {
    val fleet = try {
        quietFleet(context)
    } catch (error: CoreException) {
        logFailure("check start", error)
        return ListenableWorker.Result.failure()
    }

    return try {
        val before = pairingsOf(fleet)

        if (before?.isEmpty() == true) {
            clearAttention(context)
            cancelAttentionChecks(context)
            return ListenableWorker.Result.failure()
        }

        val outcome = workOutcome(checkServers(context, fleet))

        val after = pairingsOf(fleet)

        if (before == null || after == null) {
            return ListenableWorker.Result.retry()
        }

        dropLostNotices(context, before, after)
        outcome.toResult()
    } finally {
        fleet.close()
    }
}

private fun pairingsOf(fleet: MarkhorFleet): Set<String>? =
    knownPairings(fleet.servers().map { fleet.client(it.id)?.pairingId() })

/* null: a server's vault cannot be read */
fun knownPairings(ids: List<String?>): Set<String>? = if (null in ids) null else ids.filterNotNull().toSet()

private fun dropLostNotices(context: Context, before: Set<String>, after: Set<String>) {
    if (after.isEmpty()) {
        clearAttention(context)
        cancelAttentionChecks(context)
    } else if (before != after) {
        clearAttention(context, before - after)
    }
}

private fun WorkOutcome.toResult(): ListenableWorker.Result = when (this) {
    WorkOutcome.Success -> ListenableWorker.Result.success()
    WorkOutcome.Retry -> ListenableWorker.Result.retry()
    WorkOutcome.Failure -> ListenableWorker.Result.failure()
}

class AttentionWorker(context: Context, params: WorkerParameters) : CoroutineWorker(context, params) {
    override suspend fun doWork(): Result = runAttentionCheck(applicationContext)
}
