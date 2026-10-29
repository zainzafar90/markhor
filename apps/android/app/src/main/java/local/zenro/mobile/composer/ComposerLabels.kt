package local.zenro.mobile.composer

import local.zenro.mobile.core.AgentKind
import local.zenro.mobile.core.ModelsView
import local.zenro.mobile.design.agentLabel

private fun isDefaultWord(value: String): Boolean = value.isBlank() || value.equals("default", ignoreCase = true)

/* never shows the raw word "default"; the agent's name stands in until models load */
fun modelLabel(model: String, models: ModelsView?, agent: AgentKind): String {
    val options = models?.models.orEmpty()
    val named = if (isDefaultWord(model)) options.firstOrNull { it.isDefault } else options.firstOrNull { it.id == model }
    val label = named?.label ?: if (isDefaultWord(model)) "" else model

    return if (isDefaultWord(label)) agentLabel(agent) else label
}

fun effortLabel(effort: String): String =
    if (isDefaultWord(effort)) "Default" else effort.replaceFirstChar { it.uppercase() }
