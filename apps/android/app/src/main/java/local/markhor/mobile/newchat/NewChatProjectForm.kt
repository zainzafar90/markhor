package local.markhor.mobile.newchat

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.runtime.Composable
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch
import local.markhor.mobile.app.SegmentedRow
import local.markhor.mobile.core.ProjectOption
import local.markhor.mobile.design.ButtonKind
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.IconTap
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZButton
import local.markhor.mobile.design.ZText
import local.markhor.mobile.design.styleOf

@Composable
fun NewChatProjectForm(adder: NewProjectAdder, onBack: () -> Unit, onDone: (ProjectOption) -> Unit) {
    val scope = rememberCoroutineScope()
    val colors = Design.colors
    val clone = adder.kind == NewProjectKind.Clone

    Column(
        Modifier.fillMaxWidth().imePadding().navigationBarsPadding().padding(horizontal = 20.dp, vertical = 8.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            IconTap(Icon.ChevronLeft, "Back", onBack)
            ZText("New project", TextKind.Title, colors.text, maxLines = 1)
        }

        SegmentedRow("How to add the project", NewProjectKind.entries, adder.kind, { it.title }) { adder.kind = it }

        if (clone) {
            ProjectField(adder.url, "Repository URL") { adder.url = it }
        }

        ProjectField(adder.name, if (clone) "Folder name (optional)" else "Folder name") { adder.name = it }

        if (clone) {
            ProjectField(adder.parent, "Parent folder (optional)") { adder.parent = it }
        }

        ZText(
            if (clone) "Use an https://, ssh:// or user@host:path address. The parent folder is a full path on the Mac; empty uses your projects folder." else "Makes a folder in your projects folder with git and an empty first commit.",
            TextKind.Meta,
            colors.muted,
            Modifier.padding(horizontal = 4.dp),
        )
        adder.error?.let { ZText(it, TextKind.Meta, colors.failed) }

        ZButton(
            buttonTitle(adder),
            ButtonKind.Primary,
            { scope.launch { adder.submit()?.let(onDone) } },
            Modifier.fillMaxWidth(),
            enabled = adder.canSubmit,
        )
    }
}

private fun buttonTitle(adder: NewProjectAdder): String = when {
    adder.kind == NewProjectKind.Folder -> if (adder.working) "Creating…" else "Create project"
    else -> if (adder.working) "Cloning…" else "Clone project"
}

@Composable
private fun ProjectField(value: String, hint: String, onChange: (String) -> Unit) {
    val colors = Design.colors
    val shape = RoundedCornerShape(Design.radii.card.dp)

    BasicTextField(
        value = value,
        onValueChange = onChange,
        singleLine = true,
        textStyle = styleOf(TextKind.Body, colors.text),
        cursorBrush = SolidColor(colors.text),
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Uri, imeAction = ImeAction.Done),
        modifier = Modifier.fillMaxWidth().defaultMinSize(minHeight = 52.dp).background(colors.ground, shape).border(1.dp, colors.strongLine, shape),
        decorationBox = { inner ->
            Box(Modifier.padding(horizontal = 14.dp, vertical = 14.dp)) {
                if (value.isEmpty()) {
                    ZText(hint, TextKind.Body, colors.faint)
                }

                inner()
            }
        },
    )
}
