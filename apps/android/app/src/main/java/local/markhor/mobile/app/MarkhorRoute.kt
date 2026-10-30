package local.markhor.mobile.app

import local.markhor.mobile.core.ConnectionState

enum class Route { Blank, Pair, Deck }

/* one stack: pair until paired, then the inbox */
fun routeFor(connection: ConnectionState, forcePair: Boolean): Route = when {
    forcePair -> Route.Pair
    connection == ConnectionState.UNPAIRED -> Route.Pair
    connection == ConnectionState.CONNECTING -> Route.Blank
    else -> Route.Deck
}
