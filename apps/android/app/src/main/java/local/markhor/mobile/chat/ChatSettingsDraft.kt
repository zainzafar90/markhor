package local.markhor.mobile.chat

import local.markhor.mobile.core.ChatSettingsView
import local.markhor.mobile.core.ModelOption
import local.markhor.mobile.core.PermissionKind
import local.markhor.mobile.core.SettingsChange

const val SearchThreshold = 8

/* what the sheet edits; nothing applies until Done */
data class SettingsDraft(val model: String, val effort: String, val permission: PermissionKind, val plan: Boolean)

fun draftOf(view: ChatSettingsView) = SettingsDraft(view.model, view.effort, view.permission, view.plan)

/* only changed fields go to the core; null when nothing changed */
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

/* "default" or empty means the option flagged default */
fun isSelected(option: ModelOption, selected: String): Boolean =
    option.id == selected || ((selected.isBlank() || selected.equals("default", true)) && option.isDefault)
