package local.zenro.mobile.app

import local.zenro.mobile.core.AttentionAlert

/* any touch in the foreground; 30 quiet minutes open an away */
fun ZenroModel.noteInput() {
    core?.noteInput()
}

/* demo only: the check the background worker would run */
suspend fun ZenroModel.attentionCheck() = call("check") { it.backgroundCheck() }

suspend fun ZenroModel.tell(alerts: List<AttentionAlert>) {
    core?.let { tellAttention(app, it, alerts) }
}

/* demo only: pretend a long break */
fun ZenroModel.demoAway(minutes: UInt) {
    core?.demoAway(minutes)
}
