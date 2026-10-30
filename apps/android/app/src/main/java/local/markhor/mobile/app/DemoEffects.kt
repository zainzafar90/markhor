package local.markhor.mobile.app

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import local.markhor.mobile.core.InboxSnapshot

/* demo-only: --es screen away | catch-up | notify, once per launch */
@Composable
fun DemoEffects(model: MarkhorModel, launch: Launch, inbox: InboxSnapshot) {
    var done by rememberSaveable { mutableStateOf(false) }
    val ready = launch.demo && inbox.cards.isNotEmpty()

    LaunchedEffect(ready, inbox.away != null) {
        if (!ready || done) {
            return@LaunchedEffect
        }

        when (launch.screen) {
            "away", "catch-up" -> if (inbox.away == null) model.demoAway(134u) else finishAway(model, launch, inbox)
            "notify" -> model.attentionCheck().getOrNull()?.let { model.tell(it.filter { alert -> alert.failed }) }
        }

        done = launch.screen != "away" && launch.screen != "catch-up" || inbox.away != null
    }
}

private fun finishAway(model: MarkhorModel, launch: Launch, inbox: InboxSnapshot) {
    if (launch.screen == "catch-up") {
        model.catchUp.start(inbox.away?.stops.orEmpty())
    }
}
