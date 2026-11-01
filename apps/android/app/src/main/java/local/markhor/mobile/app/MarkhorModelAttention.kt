package local.markhor.mobile.app

import local.markhor.mobile.core.AttentionAlert

/* demo only: the background worker's check */
suspend fun MarkhorModel.attentionCheck() = fleetCall("check") { it.backgroundCheck() }

suspend fun MarkhorModel.tell(alerts: List<AttentionAlert>) {
    core?.let { tellAttention(app, it, alerts) }
}

/* demo only: pretend a long break */
fun MarkhorModel.demoAway(minutes: UInt) {
    core?.let { fleet -> fleet.servers().forEach { fleet.client(it.id)?.demoAway(minutes) } }
}
