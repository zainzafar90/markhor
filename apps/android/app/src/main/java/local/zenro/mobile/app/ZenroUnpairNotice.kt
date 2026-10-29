package local.zenro.mobile.app

import local.zenro.mobile.core.ConnectionState

fun ConnectionState.isPaired() = this != ConnectionState.UNPAIRED && this != ConnectionState.CONNECTING

/* a saved pairing that the server rejects, even before it ever connected */
fun showUnpairedNotice(next: ConnectionState, hadPairing: Boolean, leftByChoice: Boolean): Boolean =
    next == ConnectionState.UNPAIRED && hadPairing && !leftByChoice
