package local.markhor.mobile.deck

import local.markhor.mobile.core.AwayReason
import local.markhor.mobile.core.AwaySummary

fun awayRowText(away: AwaySummary): String = "Away ${away.label} · ${away.stops.size} changed"

fun awayDetailText(away: AwaySummary): String = "${away.needsYou} need you, ${away.failed} failed"

fun awayTag(reason: AwayReason): String = when (reason) {
    AwayReason.ASKED -> "asked you"
    AwayReason.FAILED -> "failed"
    AwayReason.FINISHED -> "finished"
    AwayReason.REPORTED -> "agent reported"
    AwayReason.BACK -> "back from shelf"
}
