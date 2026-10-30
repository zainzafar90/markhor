package local.markhor.mobile.composer

import local.markhor.mobile.core.AgentKind
import local.markhor.mobile.design.agentLabel

private fun isDefaultWord(value: String): Boolean = value.isBlank() || value.equals("default", ignoreCase = true)

/* the core resolves "default"; this only guards a blank or raw word */
fun chipLabel(modelLabel: String, agent: AgentKind): String =
    if (isDefaultWord(modelLabel)) agentLabel(agent) else modelLabel

/* ids low / medium / high show as Low / Medium / High */
fun effortLabel(effort: String): String =
    if (isDefaultWord(effort)) "Default" else effort.replaceFirstChar { it.uppercase() }

/* "default" shows the model's own default effort when it names one */
fun shownEffort(effort: String, defaultEffort: String?): String =
    if (isDefaultWord(effort) && defaultEffort != null) effortLabel(defaultEffort) else effortLabel(effort)
