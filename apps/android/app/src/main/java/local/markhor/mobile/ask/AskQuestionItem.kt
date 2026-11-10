package local.markhor.mobile.ask

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.QuestionItem
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText

@Composable
fun AskQuestionItem(item: QuestionItem, pick: Pick, onOption: (String) -> Unit, onOther: (String) -> Unit) {
    val colors = Design.colors

    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
        if (item.header.isNotBlank()) {
            ZText(item.header, TextKind.MetaStrong, colors.muted)
        }

        ZText(item.question, TextKind.Body, colors.text)

        item.options.forEach { option ->
            AskOptionRow(
                label = option.label,
                description = option.description,
                selected = option.label in pick.labels,
                multi = item.multiSelect,
                onClick = { onOption(option.label) },
            )
        }

        if (item.allowOther) {
            AskOtherField(pick.other, onChange = onOther)
        }
    }
}
