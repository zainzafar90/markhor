package local.zenro.mobile.app

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import local.zenro.mobile.core.ConnectionState
import local.zenro.mobile.deck.DeckScreen
import local.zenro.mobile.design.Design
import local.zenro.mobile.design.ZenroTheme
import local.zenro.mobile.pair.PairScreen

@Composable
fun ZenroRoot(model: ZenroModel, launch: Launch) {
    val appearance by model.settings.appearance.collectAsState()

    ZenroTheme(appearance) {
        Box(Modifier.fillMaxSize().background(Design.colors.ground).safeDrawingPadding()) {
            RootContent(model, launch)
        }
    }
}

@Composable
private fun RootContent(model: ZenroModel, launch: Launch) {
    val inbox by model.inbox.collectAsState()
    val startError by model.startError.collectAsState()
    var forcePair by rememberSaveable { mutableStateOf(launch.screen == "pair") }
    var sheetText by rememberSaveable { mutableStateOf("") }
    val sheet = decodeSheet(sheetText)
    var routed by rememberSaveable { mutableStateOf(false) }

    LaunchedEffect(inbox.cards.isNotEmpty(), routed) {
        val target = sheetForScreen(launch.screen, inbox)

        if (!routed && target != null && inbox.connection != ConnectionState.UNPAIRED) {
            sheetText = target.encode()
            routed = true
        }
    }

    when {
        startError != null -> StartFailure(startError.orEmpty())
        routeFor(inbox.connection, forcePair) == Route.Pair -> PairScreen(model, onPaired = { forcePair = false })
        routeFor(inbox.connection, forcePair) == Route.Deck -> DeckScreen(model, sheet, onSheet = { sheetText = it.encode() })
    }
}
