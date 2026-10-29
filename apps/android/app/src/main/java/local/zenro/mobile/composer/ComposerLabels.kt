package local.zenro.mobile.composer

import local.zenro.mobile.core.ModelsView

private fun isDefaultWord(value: String): Boolean = value.isBlank() || value.equals("default", ignoreCase = true)

/* never shows the raw word "default" */
fun modelLabel(model: String, models: ModelsView?): String {
    val options = models?.models.orEmpty()
    val named = if (isDefaultWord(model)) options.firstOrNull { it.isDefault } else options.firstOrNull { it.id == model }
    val label = named?.label ?: if (isDefaultWord(model)) "" else model

    return if (isDefaultWord(label)) "Default model" else label
}

fun effortLabel(effort: String): String =
    if (isDefaultWord(effort)) "Default effort" else effort.replaceFirstChar { it.uppercase() }
