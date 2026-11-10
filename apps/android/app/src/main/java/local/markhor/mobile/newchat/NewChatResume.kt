package local.markhor.mobile.newchat

import local.markhor.mobile.core.ResumedNewChat

/* a message still creating after restart refills sheet */
fun resumeStart(starter: NewChatStarter, saved: ResumedNewChat?, serverId: String, await: suspend (String) -> Result<String>): Boolean {
    if (saved == null || starter.phase.value !is StartPhase.Idle) {
        return false
    }

    starter.begin(StartInput(serverId, saved.projectId, saved.agent, saved.text, saved.model, saved.baseBranch, saved.acpAgent, saved.attachmentIds)) { await(saved.chatId) }

    return true
}
