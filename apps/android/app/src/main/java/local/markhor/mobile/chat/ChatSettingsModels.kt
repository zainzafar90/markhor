package local.markhor.mobile.chat

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import local.markhor.mobile.ask.Load
import local.markhor.mobile.core.AgentKind
import local.markhor.mobile.core.ModelOption
import local.markhor.mobile.core.ModelsView
import local.markhor.mobile.design.AgentMark
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZIcon
import local.markhor.mobile.design.ZText
import local.markhor.mobile.design.agentLabel
import local.markhor.mobile.design.styleOf

@Composable
fun ChatSettingsModels(agent: AgentKind, load: Load<ModelsView>, selected: String, onPick: (String) -> Unit) {
    val colors = Design.colors
    var query by remember { mutableStateOf("") }
    val all = (load as? Load.Ready)?.value?.models.orEmpty()

    Row(Modifier.padding(start = 4.dp, top = 8.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        AgentMark(agent)
        ZText(agentLabel(agent), TextKind.MetaStrong, colors.muted)
    }

    when (load) {
        Load.Loading -> ZText("Loading models…", TextKind.Body, colors.muted, Modifier.padding(start = 4.dp))
        is Load.Failed -> ZText("Models unavailable: ${load.message}", TextKind.Body, colors.failed, Modifier.padding(start = 4.dp))
        is Load.Ready -> groupModels(visibleModels(all, query)).forEach { group ->
            group.title?.let { ZText(it, TextKind.MetaStrong, colors.muted, Modifier.padding(start = 4.dp, top = 4.dp)) }
            ModelRows(group.models, selected, onPick)
        }
    }

    (load as? Load.Ready)?.value?.problem?.let { ZText(it, TextKind.Meta, colors.faint, Modifier.padding(start = 4.dp)) }

    if (all.size > SearchThreshold) {
        FindField(query) { query = it }
    }
}

@Composable
private fun ModelRows(models: List<ModelOption>, selected: String, onPick: (String) -> Unit) {
    Group {
        models.forEach { option ->
            Row(
                Modifier.fillMaxWidth().defaultMinSize(minHeight = 52.dp).clickable(role = Role.RadioButton) { onPick(option.id) }.padding(horizontal = 16.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                ZText(option.label, TextKind.Body, Design.colors.text, maxLines = 1)

                if (option.isDefault) {
                    DefaultTag()
                }

                Spacer(Modifier.weight(1f))

                if (isSelected(option, selected)) {
                    ZIcon(Icon.Check, Design.colors.text)
                }
            }
        }
    }
}

@Composable
private fun DefaultTag() {
    val colors = Design.colors

    ZText("Default", TextKind.Caption, colors.muted, Modifier.background(colors.raised, RoundedCornerShape(6.dp)).padding(horizontal = 8.dp, vertical = 3.dp))
}

@Composable
private fun FindField(query: String, onQuery: (String) -> Unit) {
    val colors = Design.colors
    val shape = RoundedCornerShape(Design.radii.chip.dp)

    Row(
        Modifier.fillMaxWidth().height(48.dp).background(colors.card, shape).border(1.dp, colors.line, shape).padding(horizontal = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        ZIcon(Icon.Search, colors.muted, size = 18.dp)

        Box(Modifier.weight(1f)) {
            if (query.isEmpty()) ZText("Find a model", TextKind.Body, colors.faint)

            BasicTextField(query, onQuery, Modifier.fillMaxWidth(), textStyle = styleOf(TextKind.Body, colors.text), cursorBrush = SolidColor(colors.text), singleLine = true)
        }
    }
}

/* a rounded card of rows, 1 px line */
@Composable
fun Group(content: @Composable () -> Unit) {
    val colors = Design.colors
    val shape = RoundedCornerShape(Design.radii.card.dp)

    Column(Modifier.fillMaxWidth().clip(shape).background(colors.card, shape).border(1.dp, colors.line, shape)) {
        content()
    }
}
