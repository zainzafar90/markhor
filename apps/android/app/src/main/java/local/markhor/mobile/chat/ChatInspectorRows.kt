package local.markhor.mobile.chat

import local.markhor.mobile.core.ChatHeader
import local.markhor.mobile.core.ChatSettingsView
import local.markhor.mobile.design.agentLabel

fun inspectorRows(header: ChatHeader?, settings: ChatSettingsView): List<Pair<String, String>> =
    listOfNotNull(
        header?.projectName?.let { "Project" to it },
        "Agent" to agentLabel(settings.agent),
        "Model" to settings.modelLabel,
        "Effort" to settings.effort.replaceFirstChar { it.uppercase() },
        settings.permissionOptions.firstOrNull { it.kind == settings.permission }?.let { "Permission" to it.label },
        "Plan mode" to if (settings.plan) "On" else "Off",
        header?.contextPercent?.let { "Context used" to "${it.toInt()}%" },
    )
