package local.markhor.mobile.composer

enum class HoldOutcome { Wait, Release, Drop }

const val HeldText = "Sending when the files finish. Tap send to cancel."

/* a failed file drops the hold; the text stays */
fun holdOutcome(staged: List<Staged>, text: String): HoldOutcome = when {
    staged.any { it.failed } -> HoldOutcome.Drop
    staged.any { it.id == null } -> HoldOutcome.Wait
    staged.isEmpty() && text.isBlank() -> HoldOutcome.Drop
    else -> HoldOutcome.Release
}
