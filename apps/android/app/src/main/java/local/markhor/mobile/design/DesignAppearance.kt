package local.markhor.mobile.design

enum class ThemeChoice(val label: String) {
    System("System"),
    Night("Night"),
    Dusk("Dusk"),
    Paper("Paper"),
}

enum class Roundness(val label: String) {
    Sharp("Sharp"),
    Soft("Soft"),
    Round("Round"),
}

data class Appearance(
    val theme: ThemeChoice = ThemeChoice.System,
    val roundness: Roundness = Roundness.Soft,
    val haptics: Boolean = true,
)

fun paletteFor(theme: ThemeChoice, systemDark: Boolean): R4Palette = when (theme) {
    ThemeChoice.System -> if (systemDark) R4.night else R4.paper
    ThemeChoice.Night -> R4.night
    ThemeChoice.Dusk -> R4.dusk
    ThemeChoice.Paper -> R4.paper
}

fun radiiFor(roundness: Roundness): R4Radii = when (roundness) {
    Roundness.Sharp -> R4.sharp
    Roundness.Soft -> R4.soft
    Roundness.Round -> R4.round
}

fun isLight(palette: R4Palette): Boolean = palette == R4.paper
