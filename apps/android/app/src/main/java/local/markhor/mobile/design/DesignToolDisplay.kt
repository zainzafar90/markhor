package local.markhor.mobile.design

import androidx.compose.runtime.staticCompositionLocalOf
import local.markhor.mobile.core.ToolLine
import local.markhor.mobile.core.ToolStatus

/* hides finished tool groups; failures always show */
enum class ToolDisplay(val label: String) {
    ShowAll("Show all"),
    HideSuccessful("Hide successful"),
    HideAll("Hide all"),
}

val LocalToolDisplay = staticCompositionLocalOf { ToolDisplay.ShowAll }

fun hidesTools(mode: ToolDisplay, tools: List<ToolLine>): Boolean = when (mode) {
    ToolDisplay.ShowAll -> false
    ToolDisplay.HideSuccessful -> tools.isNotEmpty() && tools.all { it.status == ToolStatus.DONE }
    ToolDisplay.HideAll -> tools.none { it.status == ToolStatus.FAILED }
}
