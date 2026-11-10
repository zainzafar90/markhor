package local.markhor.mobile.composer

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.input.TextFieldValue
import local.markhor.mobile.chat.ChatActions
import local.markhor.mobile.core.ComposerTrigger
import local.markhor.mobile.core.Suggestion
import local.markhor.mobile.core.Suggestions
import local.markhor.mobile.core.applySuggestion
import local.markhor.mobile.core.composerTrigger

class SuggestState(val result: Suggestions?, private val trigger: ComposerTrigger?, private val value: TextFieldValue) {
    /* the field value with the pick in place */
    fun pick(item: Suggestion): TextFieldValue? {
        val found = trigger ?: return null
        val done = applySuggestion(value.text, found, item.insert)

        return TextFieldValue(done.text, TextRange(done.caret.toInt()))
    }
}

/* a list shows only for the token it was fetched for */
@Composable
fun rememberSuggest(value: TextFieldValue, actions: ChatActions): SuggestState {
    val found = remember(value.text, value.selection, value.composition) {
        composerTrigger(value.text, value.selection.end.coerceIn(0, value.text.length).toUInt(), value.composition != null)
    }
    var fetched by remember { mutableStateOf<Pair<ComposerTrigger, Suggestions>?>(null) }

    LaunchedEffect(found) {
        if (found == null) {
            fetched = null
            return@LaunchedEffect
        }

        /* ChatActions logs the failure */
        actions.suggestions(found)
            .onSuccess { fetched = found to it }
            .onFailure { fetched = null }
    }

    val shown = fetched?.takeIf { found != null && it.first.sameSpan(found) }?.second

    return SuggestState(shown, found, value)
}

/* same kind and start: results still fit this token */
private fun ComposerTrigger.sameSpan(other: ComposerTrigger) = kind == other.kind && start == other.start
