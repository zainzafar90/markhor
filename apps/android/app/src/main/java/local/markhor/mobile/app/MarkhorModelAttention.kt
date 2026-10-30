package local.markhor.mobile.app

import local.markhor.mobile.core.AttentionAlert

/* any touch in the foreground; 30 quiet minutes open an away */
fun MarkhorModel.noteInput() {
    core?.noteInput()
}

/* demo only: the check the background worker would run */
suspend fun MarkhorModel.attentionCheck() = call("check") { it.backgroundCheck() }

suspend fun MarkhorModel.tell(alerts: List<AttentionAlert>) {
    core?.let { tellAttention(app, it, alerts) }
}

/* demo only: pretend a long break */
fun MarkhorModel.demoAway(minutes: UInt) {
    core?.demoAway(minutes)
}

fun MarkhorModel.pairingId(): String? = core?.pairingId()
