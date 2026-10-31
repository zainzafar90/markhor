package local.markhor.mobile.app

import local.markhor.mobile.core.AttentionAlert

/* any foreground touch; 30 quiet minutes open away */
fun MarkhorModel.noteInput() {
    core?.noteInput()
}

/* demo only: the background worker's check */
suspend fun MarkhorModel.attentionCheck() = call("check") { it.backgroundCheck() }

suspend fun MarkhorModel.tell(alerts: List<AttentionAlert>) {
    core?.let { tellAttention(app, it, alerts) }
}

/* demo only: pretend a long break */
fun MarkhorModel.demoAway(minutes: UInt) {
    core?.demoAway(minutes)
}

fun MarkhorModel.pairingId(): String? = core?.pairingId()
