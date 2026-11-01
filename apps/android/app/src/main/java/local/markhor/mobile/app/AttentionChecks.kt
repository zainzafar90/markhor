package local.markhor.mobile.app

import android.content.Context
import kotlinx.coroutines.async
import kotlinx.coroutines.awaitAll
import kotlinx.coroutines.coroutineScope
import local.markhor.mobile.core.AttentionAlert
import local.markhor.mobile.core.ChangeScope
import local.markhor.mobile.core.ClientListener
import local.markhor.mobile.core.CoreException
import local.markhor.mobile.core.MarkhorFleet
import local.markhor.mobile.pair.PairVaults

enum class CheckOutcome { Done, Offline, Failed }

enum class WorkOutcome { Success, Retry, Failure }

/* one answering server is enough */
fun workOutcome(checks: List<CheckOutcome>): WorkOutcome = when {
    CheckOutcome.Done in checks -> WorkOutcome.Success
    CheckOutcome.Offline in checks -> WorkOutcome.Retry
    else -> WorkOutcome.Failure
}

private object Quiet : ClientListener {
    override fun onChange(scope: ChangeScope) = Unit
}

/* own fleet: no stream, no cache paint */
fun quietFleet(context: Context): MarkhorFleet =
    MarkhorFleet(clientConfig(context), PairVaults(context), Quiet)

/* each server tells as soon as it answers */
suspend fun checkServers(context: Context, fleet: MarkhorFleet): List<CheckOutcome> = coroutineScope {
    fleet.servers().map { server -> async { checkServer(context, fleet, server.id) } }.awaitAll()
}

private suspend fun checkServer(context: Context, fleet: MarkhorFleet, serverId: String): CheckOutcome =
    try {
        tellAttention(context, fleet, fleet.backgroundCheckServer(serverId))
        CheckOutcome.Done
    } catch (error: CoreException.Offline) {
        logFailure("check", error)
        CheckOutcome.Offline
    } catch (error: CoreException) {
        logFailure("check", error)
        CheckOutcome.Failed
    }

/* told only once the platform posted it */
fun tellAttention(context: Context, fleet: MarkhorFleet, alerts: List<AttentionAlert>) {
    postAttention(context, alerts).groupBy { it.pairingId }.forEach { (pairing, posted) ->
        if (!fleet.confirmTold(pairing, posted.map { it.key })) {
            removeAttention(context, posted)
        }
    }
}
