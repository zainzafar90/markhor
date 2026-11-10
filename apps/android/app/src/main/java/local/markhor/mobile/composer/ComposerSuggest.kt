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

/* the old list stays until the new one lands */
@Composable
fun rememberSuggest(value: TextFieldValue, actions: ChatActions): SuggestState {
    val found = remember(value.text, value.selection, value.composition) {
        composerTrigger(value.text, value.selection.end.toUInt(), value.composition != null)
    }
    var result by remember { mutableStateOf<Suggestions?>(null) }

    LaunchedEffect(found) {
        result = if (found == null) null else actions.suggestions(found).getOrNull() ?: result
    }

    return SuggestState(if (found == null) null else result, found, value)
}
