package local.markhor.mobile.diff

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import local.markhor.mobile.design.ButtonKind
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZButton
import local.markhor.mobile.design.ZText
import local.markhor.mobile.design.styleOf

/* current branch, with switch and new branch */
@Composable
fun DiffBranchPanel(branch: DiffBranchState, viewBranch: String?) {
    val colors = Design.colors
    LaunchedEffect(viewBranch) { branch.invalidate() }

    val current = shownBranch(branch.current, viewBranch)
    val label = current ?: "Detached"

    Column(Modifier.fillMaxWidth().padding(horizontal = 20.dp, vertical = 4.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        ZButton(
            "Branch: $label",
            ButtonKind.Secondary,
            { branch.toggle() },
            Modifier.fillMaxWidth().semantics { contentDescription = "Branch $label, change branch" },
            enabled = !branch.busy,
        )

        if (branch.open) {
            if (branch.capped) {
                ZText("Showing the newest branches. Search to find others.", TextKind.Meta, colors.muted)
                BranchField(branch.search, { branch.search = it }, "Search branches…", branch.busy, "Search branches", ImeAction.Search) {
                    branch.submitSearch()
                }
            }

            branch.names.forEach { name ->
                ZButton(
                    if (name == current) "$name (current)" else name,
                    ButtonKind.Secondary,
                    { branch.run(BranchStep.Switch(name)) },
                    Modifier.fillMaxWidth().semantics { contentDescription = "Switch to $name" },
                    enabled = !branch.busy && name != current,
                )
            }

            BranchField(branch.newName, { branch.newName = it }, "New branch…", branch.busy, "New branch name", ImeAction.Done) {}
            ZButton(
                "Create branch",
                ButtonKind.Primary,
                { branch.run(BranchStep.Create(branch.newName.trim())) },
                Modifier.fillMaxWidth(),
                enabled = canCreateBranch(branch.newName, branch.busy),
            )
        }

        if (branch.busy) ZText("Working…", TextKind.Meta, colors.muted)
        else branch.problem?.let { ZText(it, TextKind.Meta, colors.failed) }
            ?: branch.notice?.let { ZText(it, TextKind.Meta, colors.muted) }
    }
}

@Composable
private fun BranchField(
    value: String, onChange: (String) -> Unit, hint: String, busy: Boolean, label: String, ime: ImeAction, onAction: () -> Unit,
) {
    val colors = Design.colors
    val shape = RoundedCornerShape(Design.radii.card.dp)

    BasicTextField(
        value = value,
        onValueChange = onChange,
        readOnly = busy,
        singleLine = true,
        textStyle = styleOf(TextKind.Body, colors.text),
        cursorBrush = SolidColor(colors.text),
        keyboardOptions = KeyboardOptions(imeAction = ime),
        keyboardActions = KeyboardActions(onSearch = { onAction() }),
        modifier = Modifier.fillMaxWidth().defaultMinSize(minHeight = 52.dp)
            .background(colors.ground, shape).border(1.dp, colors.strongLine, shape)
            .semantics { contentDescription = label },
        decorationBox = { inner ->
            Box(Modifier.padding(14.dp)) {
                if (value.isEmpty()) ZText(hint, TextKind.Body, colors.faint)
                inner()
            }
        },
    )
}
