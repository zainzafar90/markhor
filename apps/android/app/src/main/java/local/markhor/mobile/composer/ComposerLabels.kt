package local.markhor.mobile.composer

import local.markhor.mobile.core.AgentKind
import local.markhor.mobile.design.agentLabel

private fun isDefaultWord(value: String): Boolean = value.isBlank() || value.equals("default", ignoreCase = true)

/* core resolves default; guards blank or raw */
fun chipLabel(modelLabel: String, agent: AgentKind): String =
    if (isDefaultWord(modelLabel)) agentLabel(agent) else modelLabel

fun effortLabel(effort: String): String =
    if (isDefaultWord(effort)) "Default" else effort.replaceFirstChar { it.uppercase() }

/* default shows model's own default effort */
fun shownEffort(effort: String, defaultEffort: String?): String =
    if (isDefaultWord(effort) && defaultEffort != null) effortLabel(defaultEffort) else effortLabel(effort)
