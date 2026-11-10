package local.markhor.mobile.design

enum class ThemeChoice(val label: String) {
    System("System"),
    Night("Night"),
    Dusk("Dusk"),
    Paper("Paper"),
    Mocha("Catppuccin Mocha"),
    Latte("Catppuccin Latte"),
    TokyoNight("Tokyo Night"),
    TokyoDay("Tokyo Day"),
    Dracula("Dracula"),
    GithubDark("GitHub Dark"),
    GithubLight("GitHub Light"),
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
    val textSize: TextSize = TextSize.Standard,
    val codeFont: CodeFont = CodeFont.System,
    val toolDisplay: ToolDisplay = ToolDisplay.ShowAll,
    val diffColours: DiffColours = DiffColours.Standard,
)

fun paletteFor(theme: ThemeChoice, systemDark: Boolean): R4Palette = when (theme) {
    ThemeChoice.System -> if (systemDark) R4.night else R4.paper
    ThemeChoice.Night -> R4.night
    ThemeChoice.Dusk -> R4.dusk
    ThemeChoice.Paper -> R4.paper
    ThemeChoice.Mocha -> R4.mocha
    ThemeChoice.Latte -> R4.latte
    ThemeChoice.TokyoNight -> R4.tokyoNight
    ThemeChoice.TokyoDay -> R4.tokyoDay
    ThemeChoice.Dracula -> R4.dracula
    ThemeChoice.GithubDark -> R4.githubDark
    ThemeChoice.GithubLight -> R4.githubLight
}

fun radiiFor(roundness: Roundness): R4Radii = when (roundness) {
    Roundness.Sharp -> R4.sharp
    Roundness.Soft -> R4.soft
    Roundness.Round -> R4.round
}

fun isLight(palette: R4Palette): Boolean = palette in listOf(R4.paper, R4.latte, R4.tokyoDay, R4.githubLight)
