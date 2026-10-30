package local.markhor.mobile.app

import local.markhor.mobile.core.ConnectionState

fun ConnectionState.isPaired() = this != ConnectionState.UNPAIRED && this != ConnectionState.CONNECTING

/* a saved pairing that the server rejects, even before it ever connected */
fun showUnpairedNotice(next: ConnectionState, hadPairing: Boolean, leftByChoice: Boolean): Boolean =
    next == ConnectionState.UNPAIRED && hadPairing && !leftByChoice

enum class NoticeChange { SHOW, CLEAR, KEEP }

/* a 401 returns to pair; leaving by choice shows no notice */
class ConnectionNotice {
    private var leftByChoice = false
    private var last = ConnectionState.CONNECTING
    private var hadPairing = false

    fun leftByChoice() {
        leftByChoice = true
    }

    fun sawPairing(paired: Boolean) {
        hadPairing = hadPairing || paired
    }

    fun note(next: ConnectionState, paired: Boolean): NoticeChange {
        val previous = last
        val show = showUnpairedNotice(next, hadPairing || previous.isPaired(), leftByChoice)

        last = next

        if (next == ConnectionState.UNPAIRED) {
            hadPairing = false
            return if (show) NoticeChange.SHOW else NoticeChange.KEEP
        }

        leftByChoice = false
        hadPairing = hadPairing || previous.isPaired() || paired
        return NoticeChange.CLEAR
    }
}
