package local.markhor.mobile.newchat

import local.markhor.mobile.core.ResumedNewChat

/* a first message the core is still creating after a restart fills the sheet, so it cannot start twice */
fun resumeStart(starter: NewChatStarter, saved: ResumedNewChat?, await: suspend (String) -> Result<String>): Boolean {
    if (saved == null || starter.phase.value !is StartPhase.Idle) {
        return false
    }

    starter.begin(StartInput(saved.projectId, saved.agent, saved.text)) { await(saved.chatId) }

    return true
}
