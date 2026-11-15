package local.markhor.mobile.app

import local.markhor.mobile.core.ShelfRule

/* the choices match the web settings */
enum class ShelveAfter(val label: String, val days: UInt?) {
    Day("1 day", 1u),
    ThreeDays("3 days", 3u),
    Week("7 days", 7u),
    Fortnight("14 days", 14u),
    Never("Never", null),
}

/* kept on the phone; core decides who shelves */
data class ShelfPrefs(val after: ShelveAfter = ShelveAfter.ThreeDays, val keepOpenPrs: Boolean = true) {
    fun rule(): ShelfRule = ShelfRule(after.days, keepOpenPrs, emptyList())
}
