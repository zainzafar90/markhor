package local.markhor.mobile.chat

import androidx.compose.runtime.Composable
import local.markhor.mobile.core.ChatSettingsView
import local.markhor.mobile.core.OptionField
import local.markhor.mobile.core.OptionToggle
import local.markhor.mobile.core.OptionsChange

/* the toggle as the draft shows it */
fun shownToggle(toggle: OptionToggle, draft: SettingsDraft): Boolean = draft.picked[toggle.field] ?: toggle.on

/* unset: fast off, thinking on */
private fun savedOn(view: ChatSettingsView, field: OptionField): Boolean =
    if (field == OptionField.FAST_MODE) view.fastMode == true else view.thinking != false

/* only shown toggles the user flipped away from the saved state */
fun optionsChangeOf(view: ChatSettingsView, toggles: List<OptionToggle>, draft: SettingsDraft): OptionsChange? {
    val changed = toggles
        .filter { draft.picked.containsKey(it.field) && shownToggle(it, draft) != savedOn(view, it.field) }
        .associate { it.field to shownToggle(it, draft) }

    if (changed.isEmpty()) {
        return null
    }

    return OptionsChange(changed[OptionField.FAST_MODE], changed[OptionField.THINKING])
}

@Composable
fun ChatSettingsToggleRows(toggles: List<OptionToggle>, draft: SettingsDraft, onFlip: (OptionToggle) -> Unit) {
    toggles.forEach { toggle -> ToggleRow(toggle.label, shownToggle(toggle, draft)) { onFlip(toggle) } }
}
