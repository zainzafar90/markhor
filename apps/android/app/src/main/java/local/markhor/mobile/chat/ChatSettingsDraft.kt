package local.markhor.mobile.chat

import local.markhor.mobile.core.ChatSettingsView
import local.markhor.mobile.core.ModelOption
import local.markhor.mobile.core.OptionField
import local.markhor.mobile.core.PermissionKind
import local.markhor.mobile.core.SettingsChange

const val SearchThreshold = 8

/* what the sheet edits; nothing applies until Done */
data class SettingsDraft(val model: String, val effort: String, val permission: PermissionKind, val plan: Boolean, val picked: Map<OptionField, Boolean> = emptyMap())

fun draftOf(view: ChatSettingsView) = SettingsDraft(view.model, view.effort, view.permission, view.plan)

/* only changed fields go to core */
fun changeOf(view: ChatSettingsView, draft: SettingsDraft): SettingsChange? {
    val change = SettingsChange(
        model = draft.model.takeIf { it != view.model },
        effort = draft.effort.takeIf { it != view.effort },
        permission = draft.permission.takeIf { it != view.permission },
        plan = draft.plan.takeIf { it != view.plan },
    )

    return change.takeIf { it.model != null || it.effort != null || it.permission != null || it.plan != null }
}

fun visibleModels(models: List<ModelOption>, query: String): List<ModelOption> =
    if (query.isBlank()) models else models.filter { it.label.contains(query.trim(), ignoreCase = true) }

data class ModelGroup(val title: String?, val models: List<ModelOption>)

/* "anthropic/opus" names its provider; plain ids do not */
fun providerOf(id: String): String? = id.substringBefore('/', "").takeIf { it.isNotEmpty() }

/* one provider or none: a single untitled group */
fun groupModels(models: List<ModelOption>): List<ModelGroup> {
    val providers = models.map { providerOf(it.id) }

    if (providers.filterNotNull().toSet().size < 2) {
        return listOf(ModelGroup(null, models))
    }

    return providers.distinct().map { key ->
        ModelGroup(key?.replaceFirstChar { it.uppercase() }, models.filter { providerOf(it.id) == key })
    }
}

/* "default" or empty means the option flagged default */
fun isSelected(option: ModelOption, selected: String): Boolean =
    option.id == selected || ((selected.isBlank() || selected.equals("default", true)) && option.isDefault)
