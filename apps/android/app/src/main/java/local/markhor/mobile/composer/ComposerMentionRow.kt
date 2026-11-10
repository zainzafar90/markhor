package local.markhor.mobile.composer

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.rememberScrollState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.MentionChip
import local.markhor.mobile.core.mentionChips
import local.markhor.mobile.core.removeMention

fun mentionLabel(chip: MentionChip): String = (if (chip.folder) "${chip.name}/" else chip.name) + "  ✕"

/* files named with @ in the draft; tap drops one */
@Composable
fun ComposerMentionRow(model: ComposerModel, beforeDrop: () -> Unit) {
    val chips = remember(model.text) { mentionChips(model.text) }

    Row(Modifier.horizontalScroll(rememberScrollState()).padding(horizontal = 12.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        chips.forEach { chip ->
            ComposerChip(mentionLabel(chip), {
                beforeDrop()
                val next = removeMention(model.text, chip.path)

                model.change(TextFieldValue(next, TextRange(next.length)))
            })
        }
    }
}
