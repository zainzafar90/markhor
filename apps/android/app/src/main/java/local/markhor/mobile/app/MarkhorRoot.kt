package local.markhor.mobile.app

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.saveable.rememberSaveableStateHolder
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.ConnectionState
import local.markhor.mobile.core.InboxSnapshot
import local.markhor.mobile.chat.ChatScreen
import local.markhor.mobile.deck.CatchUpBar
import local.markhor.mobile.deck.DeckScreen
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.MarkhorTheme
import local.markhor.mobile.pair.PairScreen
import local.markhor.mobile.servers.ChatRef

@Composable
fun MarkhorRoot(model: MarkhorModel, launch: Launch) {
    val appearance by model.settings.appearance.collectAsState()

    MarkhorTheme(appearance) {
        Column(Modifier.fillMaxSize().background(Design.colors.ground).safeDrawingPadding()) {
            CatchUpBar(model.catchUp)
            Box(Modifier.weight(1f).fillMaxWidth()) { RootContent(model, launch) }
        }
    }
}

@Composable
private fun RootContent(model: MarkhorModel, launch: Launch) {
    val inbox by model.inbox.collectAsState()
    val startError by model.startError.collectAsState()
    var forcePair by rememberSaveable { mutableStateOf(launch.screen == "pair") }
    var sheetText by rememberSaveable { mutableStateOf("") }
    val sheet = decodeSheet(sheetText)
    var routed by rememberSaveable { mutableStateOf(false) }
    val link by model.pendingLink.collectAsState()
    val claiming by model.claiming.collectAsState()
    val route = routeFor(inbox.connection, forcePair)

    LaunchedEffect(inbox.cards.isNotEmpty(), routed) {
        val target = sheetForScreen(launch.screen, inbox)

        if (!routed && target != null && inbox.connection != ConnectionState.UNPAIRED) {
            sheetText = target.encode()
            routed = true
        }
    }

    /* a pair link while paired adds a server */
    LaunchedEffect(link, claiming, route) {
        if (link != null && !claiming && route == Route.Deck && sheet != Sheet.AddServer) {
            sheetText = Sheet.AddServer.encode()
        }
    }

    DemoEffects(model, launch, inbox)

    when {
        startError != null -> StartFailure(startError.orEmpty())
        route == Route.Pair -> PairScreen(model, onPaired = { forcePair = false })
        route == Route.Deck -> DeckOrChat(model, launch, sheet, inbox) { sheetText = it.encode() }
    }
}

/* one stack keeps inbox scroll under a chat */
@Composable
private fun DeckOrChat(model: MarkhorModel, launch: Launch, sheet: Sheet, inbox: InboxSnapshot, onSheet: (Sheet) -> Unit) {
    val holder = rememberSaveableStateHolder()
    val target by model.chatTarget.collectAsState()
    var chatKey by rememberSaveable { mutableStateOf(if (launch.lab) ChatRef(model.firstServerId(), LAB_CHAT).encode() else null) }

    val requested by model.newChatRequests.pending.collectAsState()

    /* the sheet takes the prefill itself */
    LaunchedEffect(requested) {
        if (requested != null) {
            chatKey = null
            onSheet(Sheet.NewChat())
        }
    }

    val inboxRequested by model.inboxRequests.pending.collectAsState()

    LaunchedEffect(inboxRequested) {
        if (inboxRequested) {
            chatKey = null
            onSheet(Sheet.None)
            model.inboxRequests.take()
        }
    }

    LaunchedEffect(target) {
        target?.let {
            chatKey = it.encode()
            model.chatTarget.value = null
        }
    }

    /* losing a server closes only its chat */
    LaunchedEffect(model) {
        model.serverLost.collect { lost ->
            if (ChatRef.decode(chatKey)?.serverId == lost) {
                chatKey = null
            }
        }
    }

    val staged = remember(launch.screen, inbox.cards.isNotEmpty()) { fixtureChat(launch.screen, inbox) }

    LaunchedEffect(staged) {
        staged?.let { chatKey = it.second.encode() }
    }

    val open = ChatRef.decode(chatKey)
    val width = with(LocalDensity.current) { LocalWindowInfo.current.containerSize.width.toDp() }
    val wide = width >= SPLIT_DP.dp
    val live = model.liveComposers
    val openChat = { ref: ChatRef? -> chatKey = ref?.encode() }

    if (wide) {
        SplitPanes(model, launch, sheet, onSheet, open, staged, holder, openChat, live, inspector = width >= INSPECTOR_DP.dp)
    } else if (open == null) {
        holder.SaveableStateProvider("deck") { DeckScreen(model, sheet, onSheet, onChat = { openChat(it) }) }
    } else {
        ChatScreen(model, open, launch.probe, staged?.takeIf { it.second == open }?.first, onBack = { openChat(null) }, onOpenChat = { openChat(it) }, live = live)
    }
}

/* two columns from this width, as on iPad */
private const val SPLIT_DP = 700

/* list 380 + chat 480 + pane 300 */
private const val INSPECTOR_DP = 1160

private const val LAB_CHAT = "lab-600"
