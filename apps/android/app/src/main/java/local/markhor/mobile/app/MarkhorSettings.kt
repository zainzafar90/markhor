package local.markhor.mobile.app

import android.content.Context
import androidx.core.content.edit
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import local.markhor.mobile.design.Appearance
import local.markhor.mobile.design.CodeFont
import local.markhor.mobile.design.DiffColours
import local.markhor.mobile.design.Roundness
import local.markhor.mobile.design.TextSize
import local.markhor.mobile.design.ThemeChoice
import local.markhor.mobile.design.ToolDisplay

private const val FILE = "settings"

class MarkhorSettings(context: Context) {
    private val prefs = context.getSharedPreferences(FILE, Context.MODE_PRIVATE)
    private val state = MutableStateFlow(read())

    val appearance: StateFlow<Appearance> = state.asStateFlow()
    private val shelfState = MutableStateFlow(readShelf())

    val shelf: StateFlow<ShelfPrefs> = shelfState.asStateFlow()

    fun updateShelf(next: ShelfPrefs) {
        shelfState.value = next
        prefs.edit {
            putString("shelveAfter", next.after.name)
            putBoolean("keepOpenPrs", next.keepOpenPrs)
        }
    }

    private fun readShelf() = ShelfPrefs(
        after = choice(prefs.getString("shelveAfter", null), ShelveAfter.ThreeDays),
        keepOpenPrs = prefs.getBoolean("keepOpenPrs", true),
    )

    fun update(next: Appearance) {
        state.value = next
        prefs.edit {
            putString("theme", next.theme.name)
            putString("roundness", next.roundness.name)
            putBoolean("haptics", next.haptics)
            putString("textSize", next.textSize.name)
            putString("codeFont", next.codeFont.name)
            putString("toolDisplay", next.toolDisplay.name)
            putString("diffColours", next.diffColours.name)
        }
    }

    private fun read() = Appearance(
        theme = choice(prefs.getString("theme", null), ThemeChoice.System),
        roundness = choice(prefs.getString("roundness", null), Roundness.Soft),
        haptics = prefs.getBoolean("haptics", true),
        textSize = choice(prefs.getString("textSize", null), TextSize.Standard),
        codeFont = choice(prefs.getString("codeFont", null), CodeFont.System),
        toolDisplay = choice(prefs.getString("toolDisplay", null), ToolDisplay.ShowAll),
        diffColours = choice(prefs.getString("diffColours", null), DiffColours.Standard),
    )
}

/* an unknown saved name falls back, never crashes */
private inline fun <reified E : Enum<E>> choice(name: String?, fallback: E): E =
    enumValues<E>().firstOrNull { it.name == name } ?: fallback
