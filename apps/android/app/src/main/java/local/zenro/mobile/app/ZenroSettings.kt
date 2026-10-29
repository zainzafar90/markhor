package local.zenro.mobile.app

import android.content.Context
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import local.zenro.mobile.design.Appearance
import local.zenro.mobile.design.Roundness
import local.zenro.mobile.design.ThemeChoice

private const val FILE = "settings"

class ZenroSettings(context: Context) {
    private val prefs = context.getSharedPreferences(FILE, Context.MODE_PRIVATE)
    private val state = MutableStateFlow(read())

    val appearance: StateFlow<Appearance> = state.asStateFlow()

    fun update(next: Appearance) {
        state.value = next
        prefs.edit()
            .putString("theme", next.theme.name)
            .putString("roundness", next.roundness.name)
            .putBoolean("haptics", next.haptics)
            .apply()
    }

    private fun read() = Appearance(
        theme = choice(prefs.getString("theme", null), ThemeChoice.System),
        roundness = choice(prefs.getString("roundness", null), Roundness.Soft),
        haptics = prefs.getBoolean("haptics", true),
    )
}

/* an unknown saved name falls back, never crashes */
private inline fun <reified E : Enum<E>> choice(name: String?, fallback: E): E =
    enumValues<E>().firstOrNull { it.name == name } ?: fallback
