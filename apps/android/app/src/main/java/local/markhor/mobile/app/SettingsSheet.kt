package local.markhor.mobile.app

import android.content.Context
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.coreVersion
import local.markhor.mobile.design.CodeFont
import local.markhor.mobile.design.Roundness
import local.markhor.mobile.design.SheetHeader
import local.markhor.mobile.design.DiffColours
import local.markhor.mobile.design.TextSize
import local.markhor.mobile.design.ThemeChoice
import local.markhor.mobile.design.ToolDisplay
import local.markhor.mobile.design.ZSheet

@Composable
fun SettingsSheet(model: MarkhorModel, onClose: () -> Unit, onAddServer: () -> Unit) {
    var licences by remember { mutableStateOf(false) }
    var detail by remember { mutableStateOf<String?>(null) }

    ZSheet(onClose) {
        val open = detail

        when {
            licences -> SettingsLicences(onBack = { licences = false })
            open != null -> SettingsServerDetail(model, open, onBack = { detail = null }, onRemoved = {
                detail = null

                if (!model.hasServers()) {
                    onClose()
                }
            })
            else -> SettingsBody(model, onClose, onAddServer, onLicences = { licences = true }, onServer = { detail = it })
        }
    }
}

@Composable
private fun SettingsBody(model: MarkhorModel, onClose: () -> Unit, onAddServer: () -> Unit, onLicences: () -> Unit, onServer: (String) -> Unit) {
    val appearance by model.settings.appearance.collectAsState()
    val shelf by model.settings.shelf.collectAsState()
    val context = LocalContext.current
    val version = remember { appVersion(context) }

    SheetHeader("Settings", null, onClose)

    Column(
        Modifier.verticalScroll(rememberScrollState()).padding(horizontal = 20.dp).padding(bottom = 24.dp).navigationBarsPadding(),
        verticalArrangement = Arrangement.spacedBy(18.dp),
    ) {
        SettingsGroup("Appearance") {
            MenuRow("Theme", ThemeChoice.entries, appearance.theme, { it.label }) {
                model.settings.update(appearance.copy(theme = it))
            }
            SegmentedRow("Chat text size", TextSize.entries, appearance.textSize, { it.label }) {
                model.settings.update(appearance.copy(textSize = it))
            }
            MenuRow("Code font", CodeFont.entries, appearance.codeFont, { it.label }) {
                model.settings.update(appearance.copy(codeFont = it))
            }
            MenuRow("Tool calls", ToolDisplay.entries, appearance.toolDisplay, { it.label }) {
                model.settings.update(appearance.copy(toolDisplay = it))
            }
            MenuRow("Diff colours", DiffColours.entries, appearance.diffColours, { it.label }) {
                model.settings.update(appearance.copy(diffColours = it))
            }
            SegmentedRow("Roundness", Roundness.entries, appearance.roundness, { it.label }) {
                model.settings.update(appearance.copy(roundness = it))
            }
            ToggleRow("Haptics", appearance.haptics) { model.settings.update(appearance.copy(haptics = it)) }
        }

        SettingsGroup("Shelf") {
            MenuRow("Shelve chats after", ShelveAfter.entries, shelf.after, { it.label }) {
                model.setShelf(shelf.copy(after = it))
            }
            ToggleRow("Keep chats with open PRs on the Deck", shelf.keepOpenPrs) { model.setShelf(shelf.copy(keepOpenPrs = it)) }
        }

        ServersGroup(model, onServer, onAddServer)

        SettingsGroup("About") {
            ValueRow("App", version)
            ValueRow("Core", coreVersion())
            LinkRow("Licences", onLicences)
            SettingsSupportRows(version, coreVersion())
        }
    }
}

private fun appVersion(context: Context): String =
    context.packageManager.getPackageInfo(context.packageName, 0).versionName ?: "0"
